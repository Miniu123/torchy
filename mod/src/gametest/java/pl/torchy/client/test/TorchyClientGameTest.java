package pl.torchy.client.test;

import com.mojang.blaze3d.platform.InputConstants;
import java.nio.file.Path;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestServerContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.client.gui.screens.CreditsAndAttributionScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.multiplayer.SafetyScreen;
import net.minecraft.client.gui.screens.options.AccessibilityOptionsScreen;
import net.minecraft.client.gui.screens.options.LanguageSelectScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.worldselection.CreateWorldScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import pl.torchy.client.TorchyClient;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.config.Waypoint;
import pl.torchy.client.screen.HudEditorScreen;
import pl.torchy.client.screen.TorchyServersScreen;
import pl.torchy.client.hud.HudLayout;
import pl.torchy.client.hud.Modules;
import pl.torchy.client.screen.TorchyMenuScreen;
import pl.torchy.client.screen.TorchyPauseScreen;
import pl.torchy.client.screen.TorchyServerFormScreen;
import pl.torchy.client.screen.TorchyWorldsScreen;
import pl.torchy.client.screen.TorchyTitleScreen;

/** Opens a test world, prepares armour and effects, and screenshots the Torchy HUD, menu and editor. */
public final class TorchyClientGameTest implements FabricClientGameTest {
	@Override
	public void runTest(ClientGameTestContext ctx) {
		ctx.getInput().resizeWindow(1920, 1080);
		moveToMonitor(ctx);
		ctx.runOnClient(mc -> {
			mc.options.guiScale().set(3);
			mc.resizeGui();
		});

		// Main menu (Torchy title screen), big and small window.
		ctx.waitForScreen(TorchyTitleScreen.class);
		ctx.waitTicks(20);
		ctx.getInput().setCursorPos(960, 520);
		ctx.waitTicks(5);
		log(ctx.takeScreenshot("torchy-title"));
		// Small screens: GUI scale 4 gives 480×270, the narrow layout.
		ctx.runOnClient(mc -> {
			mc.options.guiScale().set(4);
			mc.resizeGui();
		});
		ctx.waitTicks(10);
		log(ctx.takeScreenshot("torchy-title-small"));
		screenshotMenus(ctx, "gui4");
		// GUI scale 2 in full screen (960×540).
		guiScale(ctx, 2);
		screenshotMenus(ctx, "gui2");
		// Prism's default 854×480 window with GUI scale 2: only 427×240, the tightest real layout.
		setFullscreen(ctx, false);
		ctx.getInput().resizeWindow(854, 480);
		ctx.waitTicks(10);
		System.out.println("[torchy-test] window " + ctx.computeOnClient(mc -> mc.getWindow().getGuiScaledWidth() + "x" + mc.getWindow().getGuiScaledHeight()) + " (GUI)");
		screenshotMenus(ctx, "854x480");
		ctx.getInput().resizeWindow(1920, 1080);
		setFullscreen(ctx, true);
		guiScale(ctx, 3);

		// Every button of the main menu really opens its screen.
		// With no worlds yet, the world list goes straight to "Create world".
		clickAndExpect(ctx, "singleplayer", Screen.class, mc -> mc.gui.screen() instanceof SelectWorldScreen || mc.gui.screen() instanceof CreateWorldScreen
			|| mc.gui.screen() instanceof TorchyWorldsScreen);
		clickAndExpect(ctx, "multiplayer", Screen.class, mc -> mc.gui.screen() instanceof SafetyScreen || mc.gui.screen() instanceof TorchyServersScreen);

		// Torchy server list: the vanilla screen is replaced, both tabs work.
		ctx.runOnClient(mc -> mc.gui.setScreen(new JoinMultiplayerScreen(new TorchyTitleScreen())));
		ctx.waitForScreen(TorchyServersScreen.class);
		ctx.waitTicks(60);
		log(ctx.takeScreenshot("servers-recommended"));
		click(ctx, "row:0");
		click(ctx, "tab:mine");
		ctx.waitTicks(3);
		if (ctx.computeOnClient(mc -> mc.gui.screen() instanceof TorchyServersScreen t && t.onRecommendedTab())) {
			throw new AssertionError("Zakładka „Twoje serwery” się nie otworzyła");
		}
		log(ctx.takeScreenshot("servers-mine"));
		click(ctx, "tab:recommended");
		click(ctx, "row:0");
		click(ctx, "save");
		click(ctx, "tab:mine");
		ctx.waitTicks(40);
		log(ctx.takeScreenshot("servers-mine-saved"));
		if (ctx.computeOnClient(mc -> mc.gui.screen() instanceof TorchyServersScreen t ? t.target("row:0") : null) == null) {
			throw new AssertionError("„Dodaj do moich” nie dodało serwera do listy");
		}
		click(ctx, "row:0");
		click(ctx, "delete");
		ctx.waitForScreen(net.minecraft.client.gui.screens.ConfirmScreen.class);
		ctx.clickScreenButton("selectServer.deleteButton");
		ctx.waitForScreen(TorchyServersScreen.class);

		// Torchy "add server" form: preview of the typed address, resource pack choice, saving.
		click(ctx, "add");
		ctx.waitForScreen(TorchyServerFormScreen.class);
		ctx.waitTicks(10);
		log(ctx.takeScreenshot("server-add-empty"));
		ctx.runOnClient(mc -> ((TorchyServerFormScreen) mc.gui.screen()).fill("Test Hypixel", "mc.hypixel.net"));
		click(ctx, "field:Adres serwera");
		if (!ctx.computeOnClient(mc -> ((TorchyServerFormScreen) mc.gui.screen()).ipFocused())) {
			throw new AssertionError("Kliknięcie w pole adresu go nie zaznaczyło");
		}
		click(ctx, "pack:1");
		if (ctx.computeOnClient(mc -> ((TorchyServerFormScreen) mc.gui.screen()).pack()) != net.minecraft.client.multiplayer.ServerData.ServerPackStatus.ENABLED) {
			throw new AssertionError("Wybór paczek zasobów nie zadziałał");
		}
		ctx.waitTicks(90);
		log(ctx.takeScreenshot("server-add-preview"));
		click(ctx, "done");
		ctx.waitForScreen(TorchyServersScreen.class);
		ctx.waitTicks(5);
		if (ctx.computeOnClient(mc -> mc.gui.screen() instanceof TorchyServersScreen t ? t.target("row:0") : null) == null) {
			throw new AssertionError("Formularz nie dodał serwera");
		}
		click(ctx, "row:0");
		click(ctx, "edit");
		ctx.waitForScreen(TorchyServerFormScreen.class);
		click(ctx, "cancel");
		ctx.waitForScreen(TorchyServersScreen.class);
		click(ctx, "row:0");
		click(ctx, "delete");
		ctx.waitForScreen(net.minecraft.client.gui.screens.ConfirmScreen.class);
		ctx.clickScreenButton("selectServer.deleteButton");
		ctx.waitForScreen(TorchyServersScreen.class);
		click(ctx, "direct");
		ctx.waitForScreen(TorchyServerFormScreen.class);
		ctx.waitTicks(10);
		log(ctx.takeScreenshot("server-direct"));
		click(ctx, "cancel");
		ctx.waitForScreen(TorchyServersScreen.class);
		System.out.println("[torchy-test] server forms: OK");

		// Connecting: the Torchy card, and the moved vanilla Cancel button still works.
		ctx.runOnClient(mc -> net.minecraft.client.gui.screens.ConnectScreen.startConnecting(mc.gui.screen(), mc,
			net.minecraft.client.multiplayer.resolver.ServerAddress.parseString("10.255.255.1"),
			new net.minecraft.client.multiplayer.ServerData("Testowy serwer", "10.255.255.1", net.minecraft.client.multiplayer.ServerData.Type.OTHER), false, null));
		ctx.waitForScreen(net.minecraft.client.gui.screens.ConnectScreen.class);
		ctx.waitTicks(25);
		log(ctx.takeScreenshot("loading-connect"));
		ctx.clickScreenButton("gui.cancel");
		ctx.waitForScreen(TorchyServersScreen.class);
		System.out.println("[torchy-test] connect screen cancel: OK");
		click(ctx, "close");
		ctx.waitForScreen(TorchyTitleScreen.class);
		System.out.println("[torchy-test] server list: OK");
		clickAndExpect(ctx, "options", OptionsScreen.class);
		clickAndExpect(ctx, "language", LanguageSelectScreen.class);
		clickAndExpect(ctx, "accessibility", AccessibilityOptionsScreen.class);
		clickAndExpect(ctx, "credits", CreditsAndAttributionScreen.class);

		// Mods menu from the main menu: the tile switch toggles a module, × goes back.
		click(ctx, "mods");
		ctx.waitForScreen(TorchyMenuScreen.class);
		ctx.waitTicks(3);
		boolean before = ctx.computeOnClient(mc -> Modules.CLOCK.enabled());
		click(ctx, "toggle:clock");
		boolean after = ctx.computeOnClient(mc -> Modules.CLOCK.enabled());
		if (before == after) throw new AssertionError("Przełącznik Zegara w oknie modów nic nie zmienił");
		click(ctx, "toggle:clock");
		click(ctx, "cat:pvp");
		click(ctx, "tile:crosshair");
		ctx.waitTicks(3);
		log(ctx.takeScreenshot("torchy-menu-title"));
		click(ctx, "close");
		ctx.waitForScreen(TorchyTitleScreen.class);
		click(ctx, "torchy");
		ctx.waitForScreen(TorchyMenuScreen.class);
		ctx.setScreen(TorchyTitleScreen::new);
		ctx.waitTicks(3);
		System.out.println("[torchy-test] main menu buttons: OK");

		// Waiting screens in the Torchy style.
		ctx.setScreen(() -> new net.minecraft.client.gui.screens.GenericMessageScreen(net.minecraft.network.chat.Component.translatable("menu.savingLevel")));
		ctx.waitTicks(15);
		log(ctx.takeScreenshot("loading-message"));
		ctx.setScreen(() -> {
			var p = new net.minecraft.client.gui.screens.ProgressScreen(false);
			p.progressStart(net.minecraft.network.chat.Component.literal("Usuwanie świata"));
			p.progressStage(net.minecraft.network.chat.Component.literal("Usuwanie plików"));
			p.progressStagePercentage(62);
			return p;
		});
		ctx.waitTicks(15);
		log(ctx.takeScreenshot("loading-progress"));
		ctx.setScreen(() -> new net.minecraft.client.gui.screens.DisconnectedScreen(new TorchyTitleScreen(),
			net.minecraft.network.chat.Component.translatable("connect.failed"),
			net.minecraft.network.chat.Component.literal("Połączenie odrzucone: serwer jest wyłączony.")));
		ctx.waitTicks(20);
		log(ctx.takeScreenshot("loading-disconnected"));
		ctx.setScreen(TorchyTitleScreen::new);
		ctx.waitTicks(3);

		// Turn on the new HUD modules for the in-game screenshot.
		ctx.runOnClient(mc -> {
			for (var m : java.util.List.of(Modules.FPS, Modules.CPS, Modules.COORDS, Modules.COMPASS, Modules.CLOCK, Modules.COMBO,
					Modules.REACH, Modules.SPEED, Modules.ITEMS, Modules.SESSION, Modules.DAYTIME, Modules.CLEAR_WEATHER)) {
				m.setEnabled(true);
			}
		});
		try (TestSingleplayerContext sp = ctx.worldBuilder().create()) {
			TestServerContext server = sp.getServer();
			server.runCommand("gamemode survival @a");
			server.runCommand("time set 12600");
			server.runCommand("weather rain");
			server.runCommand("summon zombie ~2 ~ ~2 {NoAI:1b,Invulnerable:1b,PersistenceRequired:1b}");
			server.runCommand("item replace entity @a armor.head with netherite_helmet[damage=49]");
			server.runCommand("item replace entity @a armor.chest with netherite_chestplate[damage=80]");
			server.runCommand("item replace entity @a armor.legs with netherite_leggings");
			server.runCommand("item replace entity @a armor.feet with netherite_boots[damage=183]");
			server.runCommand("item replace entity @a weapon.mainhand with netherite_sword[damage=400]");
			server.runCommand("give @a arrow 48");
			server.runCommand("give @a ender_pearl 9");
			server.runCommand("give @a golden_apple 5");
			server.runCommand("give @a totem_of_undying 1");
			server.runCommand("effect give @a strength 165 1");
			server.runCommand("effect give @a speed 72 1");
			server.runCommand("effect give @a fire_resistance 390 0");
			ctx.waitTicks(100);
			ctx.runOnClient(mc -> TorchyConfig.get().addWaypoint(TorchyClient.worldKey(mc),
				new Waypoint("Baza", mc.player.getBlockX() + 22, mc.player.getBlockY(), mc.player.getBlockZ() - 14, 0xFFB800)));

			// Hit the zombie twice for Combo and Reach.
			ctx.runOnClient(mc -> {
				var z = mc.level.getEntitiesOfClass(net.minecraft.world.entity.monster.zombie.Zombie.class, mc.player.getBoundingBox().inflate(6)).stream().findFirst().orElse(null);
				if (z != null) {
					mc.player.lookAt(net.minecraft.commands.arguments.EntityAnchorArgument.Anchor.EYES, z.getEyePosition());
					mc.gameMode.attack(mc.player, z);
				}
			});
			ctx.waitTicks(12);
			ctx.runOnClient(mc -> {
				var z = mc.level.getEntitiesOfClass(net.minecraft.world.entity.monster.zombie.Zombie.class, mc.player.getBoundingBox().inflate(6)).stream().findFirst().orElse(null);
				if (z != null) mc.gameMode.attack(mc.player, z);
				mc.player.setYRot(mc.player.getYRot() + 120);
			});
			ctx.getInput().holdKey(o -> o.keyUp);
			for (int i = 0; i < 6; i++) {
				ctx.getInput().pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
				ctx.waitTick();
			}
			ctx.getInput().holdKey(o -> o.keyAttack);
			ctx.waitTicks(3);
			log(ctx.takeScreenshot("torchy-hud"));
			ctx.getInput().releaseKey(o -> o.keyAttack);
			ctx.getInput().releaseKey(o -> o.keyUp);

			ctx.runOnClient(mc -> {
				mc.player.setXRot(0);
				mc.player.setYRot(-90);
			});
			ctx.waitTicks(3);
			log(ctx.takeScreenshot("torchy-before-zoom"));
			// F1 hides the Torchy HUD together with the vanilla one.
			ctx.runOnClient(mc -> mc.gui.hud.toggle());
			ctx.waitTicks(3);
			log(ctx.takeScreenshot("torchy-hud-f1"));
			ctx.runOnClient(mc -> mc.gui.hud.toggle());
			ctx.waitTicks(3);
			ctx.getInput().holdKey(InputConstants.KEY_C);
			ctx.waitTicks(15);
			ctx.runOnClient(mc -> System.out.println("[torchy-test] zoom active=" + Modules.ZOOM.active() + " divisor=" + Modules.ZOOM.divisor(1)));
			log(ctx.takeScreenshot("torchy-zoom"));
			ctx.getInput().releaseKey(InputConstants.KEY_C);
			ctx.waitTicks(10);

			// Pause menu (Esc) in the Torchy style: Torchy Client button and back to the game.
			ctx.runOnClient(mc -> mc.pauseGame(false));
			ctx.waitForScreen(TorchyPauseScreen.class);
			ctx.waitTicks(15);
			log(ctx.takeScreenshot("pause"));
			click(ctx, "torchy");
			ctx.waitForScreen(TorchyMenuScreen.class);
			ctx.setScreen(TorchyPauseScreen::new);
			ctx.waitTicks(3);
			click(ctx, "editor");
			ctx.waitForScreen(HudEditorScreen.class);
			ctx.setScreen(TorchyPauseScreen::new);
			ctx.waitTicks(3);
			click(ctx, "back");
			log(ctx.takeScreenshot("pause-closing"));
			ctx.waitFor(mc -> mc.gui.screen() == null, 40);
			System.out.println("[torchy-test] pause menu: OK");

			// Inventory: quick open animation, and the close plays its animation before the screen goes.
			ctx.runOnClient(mc -> mc.gui.setScreen(new net.minecraft.client.gui.screens.inventory.InventoryScreen(mc.player)));
			log(ctx.takeScreenshot("inventory-opening"));
			ctx.waitTicks(10);
			log(ctx.takeScreenshot("inventory-open"));
			ctx.runOnClient(mc -> mc.player.closeContainer());
			if (!ctx.computeOnClient(mc -> mc.gui.screen() instanceof net.minecraft.client.gui.screens.inventory.InventoryScreen)) {
				throw new AssertionError("Ekwipunek zamknął się bez animacji");
			}
			log(ctx.takeScreenshot("inventory-closing"));
			ctx.waitFor(mc -> mc.gui.screen() == null, 20);
			System.out.println("[torchy-test] inventory close animation: OK");
			ctx.setScreen(() -> new TorchyMenuScreen(null, Modules.MINIMAP));
			ctx.waitTicks(10);
			log(ctx.takeScreenshot("torchy-menu"));
			ctx.getInput().setCursorPos(800, 600);
			ctx.getInput().scroll(-10);
			ctx.waitTicks(5);
			log(ctx.takeScreenshot("torchy-menu-scrolled"));

			// Search: focusing the box must switch on SDL text input, or real typing never reaches it.
			click(ctx, "search");
			ctx.waitTicks(2);
			ctx.runOnClient(mc -> System.out.println("[torchy-test] search focused=" + (mc.gui.screen() instanceof TorchyMenuScreen t && t.searchFocused())
					+ " sdl text input=" + org.lwjgl.sdl.SDLKeyboard.SDL_TextInputActive(mc.getWindow().handle())));
			boolean typing = ctx.computeOnClient(mc -> org.lwjgl.sdl.SDLKeyboard.SDL_TextInputActive(mc.getWindow().handle()));
			if (!typing) throw new AssertionError("Wyszukiwarka nie włączyła wpisywania tekstu (SDL)");
			ctx.getInput().typeChars("zoom");
			ctx.waitTicks(3);
			log(ctx.takeScreenshot("torchy-menu-search"));
			ctx.getInput().pressKey(InputConstants.KEY_ESCAPE);
			boolean stillTyping = ctx.computeOnClient(mc -> org.lwjgl.sdl.SDLKeyboard.SDL_TextInputActive(mc.getWindow().handle()));
			if (stillTyping) throw new AssertionError("Wpisywanie tekstu zostało włączone po wyjściu z wyszukiwarki");
			System.out.println("[torchy-test] search text input: OK");

			ctx.setScreen(() -> new HudEditorScreen(null));
			ctx.waitTicks(10);
			log(ctx.takeScreenshot("torchy-editor"));
			// Editor: Elementy panel switches modules, the wheel resizes the element under the cursor.
			click(ctx, "panel");
			boolean clockBefore = ctx.computeOnClient(mc -> Modules.CLOCK.enabled());
			click(ctx, "panel:clock");
			if (clockBefore == ctx.computeOnClient(mc -> Modules.CLOCK.enabled())) throw new AssertionError("Panel Elementy nie przełączył Zegara");
			click(ctx, "panel:clock");
			log(ctx.takeScreenshot("torchy-editor-panel"));
			click(ctx, "panel");
			float scaleBefore = ctx.computeOnClient(mc -> Modules.ARMOR.state().hudScale);
			int[] armor = ctx.computeOnClient(mc -> HudLayout.bounds(Modules.ARMOR, mc, mc.getWindow().getGuiScaledWidth(), mc.getWindow().getGuiScaledHeight(), false));
			double gs = ctx.computeOnClient(mc -> mc.getWindow().getGuiScale());
			ctx.getInput().setCursorPos((armor[0] + armor[2] / 2.0) * gs, (armor[1] + armor[3] / 2.0) * gs);
			ctx.getInput().scroll(-2);
			ctx.waitTicks(3);
			float after2 = ctx.computeOnClient(mc -> Modules.ARMOR.state().hudScale);
			if (!(after2 < scaleBefore)) throw new AssertionError("Kółko myszy nie zmniejszyło Armor Status (" + scaleBefore + " -> " + after2 + ")");
			log(ctx.takeScreenshot("torchy-editor-resized"));
			ctx.runOnClient(mc -> Modules.ARMOR.resetPosition());
			System.out.println("[torchy-test] editor panel and resize: OK");
			ctx.setScreen(() -> null);
			ctx.waitTicks(5);
		}

		// The saved test world in the Torchy worlds list.
		ctx.waitForScreen(TorchyTitleScreen.class);
		ctx.runOnClient(mc -> mc.gui.setScreen(new SelectWorldScreen(new TorchyTitleScreen())));
		ctx.waitFor(mc -> mc.gui.screen() instanceof TorchyWorldsScreen w && w.worldCount() > 0, 200);
		ctx.waitTicks(20);
		log(ctx.takeScreenshot("worlds"));
		click(ctx, "row:0");
		if (ctx.computeOnClient(mc -> ((TorchyWorldsScreen) mc.gui.screen()).selectedId()) == null) {
			throw new AssertionError("Kliknięcie świata go nie zaznaczyło");
		}
		ctx.getInput().setCursorPos(10, 10);
		ctx.waitTicks(10);
		log(ctx.takeScreenshot("worlds-selected"));
		click(ctx, "close");
		ctx.waitForScreen(TorchyTitleScreen.class);
		System.out.println("[torchy-test] worlds list: OK");
	}

	/**
	 * Puts the game full screen on the second monitor (iiyama PL2288H on HDMI-A-1) if it is connected.
	 * On Wayland a window cannot move itself, but SDL uses the requested position to pick the
	 * monitor for full screen. Without that monitor the test stays in a normal 1920×1080 window.
	 */
	private static void moveToMonitor(ClientGameTestContext ctx) {
		ctx.runOnClient(mc -> {
			java.nio.IntBuffer displays = org.lwjgl.sdl.SDLVideo.SDL_GetDisplays();
			if (displays == null) return;
			for (int i = 0; i < displays.remaining(); i++) {
				int id = displays.get(i);
				String n = org.lwjgl.sdl.SDLVideo.SDL_GetDisplayName(id);
				System.out.println("[torchy-test] monitor " + id + ": " + n);
				if (n == null || !(n.contains("HDMI-A-1") || n.contains("PL2288") || n.toLowerCase(java.util.Locale.ROOT).contains("iiyama"))) continue;
				try (org.lwjgl.sdl.SDL_Rect r = org.lwjgl.sdl.SDL_Rect.malloc()) {
					if (org.lwjgl.sdl.SDLVideo.SDL_GetDisplayBounds(id, r)) {
						long win = mc.getWindow().handle();
						org.lwjgl.sdl.SDLVideo.SDL_SetWindowPosition(win, r.x(), r.y());
						org.lwjgl.sdl.SDLVideo.SDL_SetWindowFullscreen(win, true);
						org.lwjgl.sdl.SDLVideo.SDL_SyncWindow(win);
						System.out.println("[torchy-test] full screen on " + n + " (" + r.w() + "x" + r.h() + ")");
						return;
					}
				}
			}
		});
		ctx.waitTicks(10);
		System.out.println("[torchy-test] framebuffer " + ctx.computeOnClient(mc -> mc.getWindow().getWidth() + "x" + mc.getWindow().getHeight()));
	}

	private static void guiScale(ClientGameTestContext ctx, int scale) {
		ctx.runOnClient(mc -> {
			mc.options.guiScale().set(scale);
			mc.resizeGui();
		});
		ctx.waitTicks(10);
	}

	private static void setFullscreen(ClientGameTestContext ctx, boolean on) {
		ctx.runOnClient(mc -> {
			long win = mc.getWindow().handle();
			org.lwjgl.sdl.SDLVideo.SDL_SetWindowFullscreen(win, on);
			org.lwjgl.sdl.SDLVideo.SDL_SyncWindow(win);
		});
		ctx.waitTicks(15);
	}

	/** Screenshots the main menu and the mods menu at the current size, then returns to the main menu. */
	private static void screenshotMenus(ClientGameTestContext ctx, String tag) {
		ctx.setScreen(TorchyTitleScreen::new);
		ctx.waitTicks(5);
		log(ctx.takeScreenshot("size-" + tag + "-title"));
		ctx.setScreen(() -> new TorchyMenuScreen(new TorchyTitleScreen(), Modules.MINIMAP));
		ctx.waitTicks(5);
		log(ctx.takeScreenshot("size-" + tag + "-mods"));
		ctx.setScreen(TorchyTitleScreen::new);
		ctx.waitTicks(5);
	}

	/** Clicks the element with this label on the current Torchy screen (title screen or mods menu). */
	private static void click(ClientGameTestContext ctx, String label) {
		ctx.waitTicks(2);
		int[] t = ctx.computeOnClient(mc -> {
			Screen s = mc.gui.screen();
			if (s instanceof TorchyTitleScreen title) return title.target(label);
			if (s instanceof TorchyMenuScreen menu) return menu.target(label);
			if (s instanceof TorchyServersScreen servers) return servers.target(label);
			if (s instanceof HudEditorScreen editor) return editor.target(label);
			if (s instanceof TorchyServerFormScreen form) return form.target(label);
			if (s instanceof TorchyWorldsScreen worlds) return worlds.target(label);
			if (s instanceof TorchyPauseScreen pause) return pause.target(label);
			return null;
		});
		if (t == null) throw new AssertionError("Nie ma przycisku „" + label + "” na ekranie");
		double scale = ctx.computeOnClient(mc -> mc.getWindow().getGuiScale());
		System.out.println("[torchy-test] click " + label + " at " + t[0] + "," + t[1] + " (gui " + ctx.computeOnClient(mc -> mc.getWindow().getGuiScaledWidth() + "x" + mc.getWindow().getGuiScaledHeight()) + ", scale " + scale + ")");
		ctx.getInput().setCursorPos(t[0] * scale + scale / 2, t[1] * scale + scale / 2);
		ctx.getInput().pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
		ctx.waitTicks(2);
	}

	private static void clickAndExpect(ClientGameTestContext ctx, String label, Class<? extends Screen> screen) {
		clickAndExpect(ctx, label, screen, mc -> screen.isInstance(mc.gui.screen()));
	}

	private static void clickAndExpect(ClientGameTestContext ctx, String label, Class<? extends Screen> screen, java.util.function.Predicate<net.minecraft.client.Minecraft> check) {
		click(ctx, label);
		ctx.waitFor(check, 100);
		System.out.println("[torchy-test] " + label + " -> " + ctx.computeOnClient(mc -> mc.gui.screen().getClass().getSimpleName()));
		ctx.setScreen(TorchyTitleScreen::new);
		ctx.waitTicks(3);
	}

	private static void log(Path p) {
		System.out.println("[torchy-test] screenshot: " + p.toAbsolutePath());
	}
}
