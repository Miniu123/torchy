package pl.torchy.client;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.fabricmc.loader.api.FabricLoader;
import org.jspecify.annotations.Nullable;
import net.minecraft.client.KeyMapping;
import net.fabricmc.fabric.api.client.screen.v1.ScreenEvents;
import net.fabricmc.fabric.api.client.screen.v1.Screens;
import net.fabricmc.fabric.api.event.player.AttackEntityCallback;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.world.InteractionResult;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.config.Waypoint;
import pl.torchy.client.hud.HudLayout;
import pl.torchy.client.hud.Module;
import pl.torchy.client.hud.Modules;
import pl.torchy.client.screen.HudEditorScreen;
import pl.torchy.client.screen.ContainerAnim;
import pl.torchy.client.screen.TorchyMenuScreen;
import pl.torchy.client.screen.TorchyPauseScreen;

/**
 * Torchy Client: the in-game part of "Tryb Torchy" in the Torchy launcher.
 * Everything here is visual (HUD, menu, crosshair, hand item size) or uses the
 * game's own video options; nothing gives an advantage over other players.
 */
public final class TorchyClient implements ClientModInitializer {
	public static final String MOD_ID = "torchy";
	private static final int[] WAYPOINT_COLORS = {0xFFB800, 0xFF8A00, 0x5CC8FF, 0x7CE38B, 0xE8394D, 0xB07CFF};

	public static final KeyMapping.Category CATEGORY = KeyMapping.Category.register(id("main"));
	private static KeyMapping menuKey;
	private static KeyMapping editorKey;
	private static KeyMapping keystrokesKey;
	private static KeyMapping minimapKey;
	private static KeyMapping waypointKey;
	private static KeyMapping zoomKey;

	public static Identifier id(String path) {
		return Identifier.fromNamespaceAndPath(MOD_ID, path);
	}

	/** "2.0" from the mod version 2.0.x. */
	public static String version() {
		String v = FabricLoader.getInstance().getModContainer(MOD_ID).map(c -> c.getMetadata().getVersion().getFriendlyString()).orElse("2.0");
		String[] p = v.split("\\.");
		return p.length >= 2 ? p[0] + "." + p[1] : v;
	}

	/** Key for per-world waypoints. */
	public static String worldKey(Minecraft mc) {
		String world;
		if (mc.getSingleplayerServer() != null) world = "sp:" + mc.getSingleplayerServer().getWorldData().getLevelName();
		else if (mc.getCurrentServer() != null) world = "mp:" + mc.getCurrentServer().ip;
		else world = "?";
		String dim = mc.level != null ? mc.level.dimension().identifier().toString() : "?";
		return world + "/" + dim;
	}

	public static boolean isMenuKey(net.minecraft.client.input.KeyEvent event) {
		return menuKey != null && menuKey.matches(event);
	}

	@Override
	public void onInitializeClient() {
		TorchyConfig.get();
		menuKey = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.torchy.menu", InputConstants.KEY_RSHIFT, CATEGORY));
		editorKey = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.torchy.editor", InputConstants.UNKNOWN.getValue(), CATEGORY));
		keystrokesKey = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.torchy.keystrokes", InputConstants.KEY_K, CATEGORY));
		minimapKey = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.torchy.minimap", InputConstants.KEY_M, CATEGORY));
		waypointKey = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.torchy.waypoint", InputConstants.KEY_B, CATEGORY));
		zoomKey = KeyMappingHelper.registerKeyMapping(new KeyMapping("key.torchy.zoom", InputConstants.KEY_C, CATEGORY));

		AttackEntityCallback.EVENT.register((player, level, hand, entity, hit) -> {
			if (level.isClientSide()) PvpStats.onAttack(player, entity);
			return InteractionResult.PASS;
		});
		// A "Torchy" button on the pause menu and the vanilla title screen opens the mods menu.
		ScreenEvents.AFTER_INIT.register((client, screen, w, h) -> {
			if ((screen instanceof PauseScreen && !(screen instanceof TorchyPauseScreen)) || screen.getClass() == TitleScreen.class) {
				Screens.getWidgets(screen).add(Button.builder(Component.literal("Torchy"), b -> client.gui.setScreen(new TorchyMenuScreen(screen)))
					.bounds(4, 4, 64, 20).build());
			}
		});

		HudElementRegistry.addLast(id("hud"), (g, delta) -> HudLayout.renderAll(g, Minecraft.getInstance()));
		HudElementRegistry.replaceElement(VanillaHudElements.CROSSHAIR, vanilla -> (g, delta) -> {
			Minecraft mc = Minecraft.getInstance();
			if (!Modules.CROSSHAIR.enabled()) {
				vanilla.extractRenderState(g, delta);
			} else if (Modules.CROSSHAIR.shouldDraw(mc)) {
				Modules.CROSSHAIR.draw(g, g.guiWidth() / 2, g.guiHeight() / 2);
			}
		});
		// Potion Status shows effects itself; the vanilla icons would sit under the minimap.
		HudElementRegistry.replaceElement(VanillaHudElements.MOB_EFFECTS, vanilla -> (g, delta) -> {
			if (!Modules.POTIONS.enabled()) vanilla.extractRenderState(g, delta);
		});
		ClientTickEvents.END_CLIENT_TICK.register(TorchyClient::tick);
	}

	private static void toggle(Minecraft mc, Module m) {
		m.setEnabled(!m.enabled());
		TorchyConfig.get().save();
		if (mc.player != null) {
			mc.player.sendOverlayMessage(Component.literal(m.name + ": " + (m.enabled() ? "włączone" : "wyłączone")));
		}
	}

	private static @Nullable Object lastLevel;
	private static long joinedAt = System.currentTimeMillis();

	/** When the current world or server was joined (for the session time in the pause menu). */
	public static long worldJoinedAt() {
		return joinedAt;
	}

	private static void tick(Minecraft mc) {
		ContainerAnim.tick(mc);
		if (mc.level != lastLevel) {
			// A new world, server or dimension change keeps the session when the connection stays.
			if (lastLevel == null || mc.level == null) joinedAt = System.currentTimeMillis();
			lastLevel = mc.level;
		}
		PvpStats.tick(mc);
		Modules.ZOOM.tick(mc, zoomKey.isDown());
		while (menuKey.consumeClick()) {
			if (mc.gui.screen() == null) mc.gui.setScreen(new TorchyMenuScreen(null));
		}
		while (editorKey.consumeClick()) {
			if (mc.gui.screen() == null) mc.gui.setScreen(new HudEditorScreen(null));
		}
		while (keystrokesKey.consumeClick()) toggle(mc, Modules.KEYSTROKES);
		while (minimapKey.consumeClick()) toggle(mc, Modules.MINIMAP);
		while (waypointKey.consumeClick()) {
			if (mc.player == null || mc.level == null) continue;
			String key = worldKey(mc);
			int n = TorchyConfig.get().waypoints(key).size() + 1;
			Waypoint w = new Waypoint("Punkt " + n, mc.player.getBlockX(), mc.player.getBlockY(), mc.player.getBlockZ(), WAYPOINT_COLORS[(n - 1) % WAYPOINT_COLORS.length]);
			boolean added = TorchyConfig.get().addWaypoint(key, w);
			TorchyConfig.get().save();
			mc.player.sendOverlayMessage(Component.literal(added
				? "Zapisano " + w.name() + " (" + w.x() + ", " + w.y() + ", " + w.z() + ")"
				: "Za dużo punktów w tym świecie (usuń je w menu Torchy)."));
		}
	}
}
