package pl.torchy.client.hud;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.material.MapColor;
import pl.torchy.client.Theme;
import pl.torchy.client.TorchyClient;
import pl.torchy.client.config.ModuleState;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.config.Waypoint;

/**
 * Surface map around the player with saved waypoints. Fair by design: only the
 * top surface of loaded chunks (what you could see from above), no players, mobs
 * or caves, and nothing in dimensions with a ceiling (the Nether).
 */
public final class MinimapModule extends Module {
	private static final int CELLS = 37;
	private static final int CELL = 2;
	private static final int MAP = CELLS * CELL;
	private static final int PAD = 4;
	private static final int W = MAP + 2 * PAD;
	private final int[] colors = new int[CELLS * CELLS];
	private boolean noMap;
	private int lastX = Integer.MIN_VALUE;
	private int lastZ;
	private int lastZoom;
	private long lastUpdate;

	public MinimapModule() {
		super("minimap", "Minimap & Waypoints", "Teren i punkty, bez radaru", "Mapa powierzchni wokół gracza i Twoje punkty (B dodaje punkt, M włącza mapę). Bez graczy, mobów i jaskiń, więc bez przewagi.", Category.HUD, "M");
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.34F, 1, 0);
	}

	@Override
	public String sliderLabel() {
		return "Przybliżenie";
	}

	/** Blocks per map cell: 1 (closest) … 4. */
	private int zoom() {
		return 4 - Math.round(slider() * 3);
	}

	@Override
	public String sliderValue() {
		return switch (zoom()) {
			case 1 -> "4×";
			case 2 -> "2×";
			case 3 -> "1,5×";
			default -> "1×";
		};
	}

	@Override
	public List<OptionRow> options() {
		return List.of(OptionRow.choice("shape", "Kształt", 0, "Okrągła", "Kwadratowa"));
	}

	private boolean round() {
		return option("shape", 0) == 0;
	}

	@Override
	public boolean isHud() {
		return true;
	}

	@Override
	public int width() {
		return W;
	}

	@Override
	public int height() {
		return W + 22;
	}

	private static int shade(int argb, float f) {
		int r = Math.min(255, Math.round(((argb >> 16) & 0xFF) * f));
		int g = Math.min(255, Math.round(((argb >> 8) & 0xFF) * f));
		int b = Math.min(255, Math.round((argb & 0xFF) * f));
		return 0xFF000000 | r << 16 | g << 8 | b;
	}

	/** Re-reads the surface around the player (at most every 250 ms, or when moved/zoomed). */
	private void update(Minecraft mc) {
		Level level = mc.level;
		if (level == null || mc.player == null) return;
		noMap = level.dimensionType().hasCeiling();
		if (noMap) return;
		int px = mc.player.getBlockX();
		int pz = mc.player.getBlockZ();
		int zoom = zoom();
		long now = System.currentTimeMillis();
		if (px == lastX && pz == lastZ && zoom == lastZoom && now - lastUpdate < 1000) return;
		if (now - lastUpdate < 250 && zoom == lastZoom) return;
		lastX = px;
		lastZ = pz;
		lastZoom = zoom;
		lastUpdate = now;
		BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
		int half = CELLS / 2;
		for (int cz = 0; cz < CELLS; cz++) {
			for (int cx = 0; cx < CELLS; cx++) {
				int x = px + (cx - half) * zoom;
				int z = pz + (cz - half) * zoom;
				int color = 0xFF151829;
				if (level.hasChunk(x >> 4, z >> 4)) {
					int y = level.getHeight(Heightmap.Types.WORLD_SURFACE, x, z) - 1;
					pos.set(x, y, z);
					BlockState state = level.getBlockState(pos);
					MapColor mc0 = state.getMapColor(level, pos);
					int north = level.getHeight(Heightmap.Types.WORLD_SURFACE, x, z - zoom) - 1;
					float light = y > north ? 1.12F : y < north ? 0.82F : 1.0F;
					color = mc0 == MapColor.NONE ? 0xFF151829 : shade(0xFF000000 | mc0.col, light);
				}
				colors[cz * CELLS + cx] = color;
			}
		}
	}

	private boolean inside(int cx, int cz) {
		if (!round()) return true;
		float d = (cx - CELLS / 2.0F + 0.5F) * (cx - CELLS / 2.0F + 0.5F) + (cz - CELLS / 2.0F + 0.5F) * (cz - CELLS / 2.0F + 0.5F);
		return d <= (CELLS / 2.0F) * (CELLS / 2.0F);
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		Theme.panel(g, 0, 0, W, height());
		boolean live = mc.level != null && mc.player != null;
		if (live) update(mc);
		int ox = PAD;
		int oy = PAD;
		if (!live || noMap) {
			Theme.box(g, ox, oy, MAP, MAP, 0xFF151829);
			g.centeredText(font, live ? "Brak mapy" : "Minimapa", ox + MAP / 2, oy + MAP / 2 - 9, Theme.MUTED);
			if (live) g.centeredText(font, "w tym wymiarze", ox + MAP / 2, oy + MAP / 2 + 2, Theme.MUTED);
		} else {
			// Merge runs of equal colour into one fill.
			for (int cz = 0; cz < CELLS; cz++) {
				int cx = 0;
				while (cx < CELLS) {
					if (!inside(cx, cz)) {
						cx++;
						continue;
					}
					int c = colors[cz * CELLS + cx];
					int end = cx + 1;
					while (end < CELLS && inside(end, cz) && colors[cz * CELLS + end] == c) end++;
					g.fill(ox + cx * CELL, oy + cz * CELL, ox + end * CELL, oy + (cz + 1) * CELL, c);
					cx = end;
				}
			}
			drawWaypoints(g, mc, ox, oy);
			drawPlayer(g, mc, ox + MAP / 2, oy + MAP / 2);
		}
		drawRim(g, font, ox, oy);
		String coords = live ? "X " + mc.player.getBlockX() + "  Y " + mc.player.getBlockY() + "  Z " + mc.player.getBlockZ() : "X 128  Y 64  Z -342";
		g.centeredText(font, coords, W / 2, W + 1, Theme.TEXT);
		String biome = live ? mc.level.getBiome(mc.player.blockPosition()).unwrapKey()
			.map(k -> Component.translatable("biome." + k.identifier().getNamespace() + "." + k.identifier().getPath()).getString()).orElse("?")
			: "Równiny";
		g.centeredText(font, font.plainSubstrByWidth(biome, W - 6), W / 2, W + 11, Theme.MUTED);
	}

	private void drawRim(GuiGraphicsExtractor g, Font font, int ox, int oy) {
		int c = MAP / 2;
		if (round()) {
			// Gold ring: cells just outside the circle.
			for (int cz = -1; cz <= CELLS; cz++) {
				for (int cx = -1; cx <= CELLS; cx++) {
					boolean in = cx >= 0 && cz >= 0 && cx < CELLS && cz < CELLS && inside(cx, cz);
					if (in) continue;
					boolean near = (cx + 1 < CELLS && cx + 1 >= 0 && cz >= 0 && cz < CELLS && inside(cx + 1, cz))
						|| (cx - 1 >= 0 && cx - 1 < CELLS && cz >= 0 && cz < CELLS && inside(cx - 1, cz))
						|| (cz + 1 < CELLS && cz + 1 >= 0 && cx >= 0 && cx < CELLS && inside(cx, cz + 1))
						|| (cz - 1 >= 0 && cz - 1 < CELLS && cx >= 0 && cx < CELLS && inside(cx, cz - 1));
					if (near) g.fill(ox + cx * CELL, oy + cz * CELL, ox + (cx + 1) * CELL, oy + (cz + 1) * CELL, Theme.GOLD);
				}
			}
			badge(g, font, "N", ox + c, oy - 1, Theme.GOLD);
			badge(g, font, "S", ox + c, oy + MAP - 7, Theme.TEXT);
			badge(g, font, "W", ox + 2, oy + c - 4, Theme.TEXT);
			badge(g, font, "E", ox + MAP - 2, oy + c - 4, Theme.TEXT);
		} else {
			Theme.frame(g, ox - 1, oy - 1, MAP + 2, MAP + 2, Theme.GOLD);
			g.centeredText(font, "N", ox + c, oy + 2, Theme.GOLD);
		}
	}

	private static void badge(GuiGraphicsExtractor g, Font font, String s, int cx, int y, int color) {
		Theme.box(g, cx - 5, y - 1, 10, 10, Theme.NAVY2);
		Theme.frame(g, cx - 5, y - 1, 10, 10, 0xB0FFB800);
		g.centeredText(font, s, cx, y + 1, color);
	}

	private void drawPlayer(GuiGraphicsExtractor g, Minecraft mc, int cx, int cy) {
		float yaw = mc.player.getYRot();
		g.pose().pushMatrix();
		g.pose().translate(cx, cy);
		g.pose().rotate((float) Math.toRadians(yaw + 180));
		// Arrow pointing up (north at 0 rotation), drawn from rows.
		int[][] rows = {{0, 0}, {-1, 1}, {-1, 1}, {-2, 2}, {-2, 2}, {-3, -1}, {1, 3}};
		for (int i = 0; i < rows.length; i++) {
			int y = i - 4;
			g.fill(rows[i][0] - 1, y, rows[i][1] + 2, y + 1, Theme.NAVY);
		}
		for (int i = 0; i < rows.length; i++) {
			int y = i - 4;
			g.fill(rows[i][0], y, rows[i][1] + 1, y + 1, 0xFFFFFFFF);
		}
		g.pose().popMatrix();
	}

	private void drawWaypoints(GuiGraphicsExtractor g, Minecraft mc, int ox, int oy) {
		List<Waypoint> list = TorchyConfig.get().waypoints(TorchyClient.worldKey(mc));
		int zoom = zoom();
		float r = MAP / 2.0F - 3;
		for (Waypoint w : list) {
			float dx = (w.x() - mc.player.getBlockX()) / (float) zoom * CELL;
			float dz = (w.z() - mc.player.getBlockZ()) / (float) zoom * CELL;
			if (round()) {
				float d = (float) Math.sqrt(dx * dx + dz * dz);
				if (d > r) {
					dx = dx / d * r;
					dz = dz / d * r;
				}
			} else {
				dx = Math.max(-r, Math.min(r, dx));
				dz = Math.max(-r, Math.min(r, dz));
			}
			int x = ox + MAP / 2 + Math.round(dx);
			int y = oy + MAP / 2 + Math.round(dz);
			g.fill(x - 3, y - 3, x + 3, y + 3, Theme.NAVY);
			g.fill(x - 2, y - 2, x + 2, y + 2, 0xFF000000 | w.color());
		}
	}
}
