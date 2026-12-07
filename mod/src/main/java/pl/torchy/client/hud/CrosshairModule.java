package pl.torchy.client.hud;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.world.level.GameType;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** Custom crosshair: shape, colour and size. Replaces the vanilla crosshair while on. */
public final class CrosshairModule extends Module {
	public static final int[] COLORS = {0xFFB800, 0xFF8A00, 0xFFFFFF, 0x7CE38B, 0x5CC8FF, 0xE8394D};
	/** Thin "^" arrow, the default shape. */
	public static final int ARROW = 4;

	public CrosshairModule() {
		super("crosshair", "Crosshair Customizer", "Kształt, kolor i rozmiar", "Własny celownik zamiast zwykłego: cienka strzałka ^, krzyż, kropka, oba albo okrąg, w kolorach motywu. Czubek strzałki to dokładnie środek ekranu.", Category.PVP, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.4F, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return "Rozmiar";
	}

	public int size() {
		return 2 + Math.round(slider() * 8);
	}

	@Override
	public String sliderValue() {
		return size() + " px";
	}

	@Override
	public List<OptionRow> options() {
		return List.of(OptionRow.choice("style", "Kształt", ARROW, "Krzyż", "Oba", "Kropka", "Okrąg", "Strzałka"),
			OptionRow.colors("color", "Kolor", 0, COLORS));
	}

	public boolean shouldDraw(Minecraft mc) {
		return mc.options.getCameraType().isFirstPerson() && mc.gameMode != null && mc.gameMode.getPlayerMode() != GameType.SPECTATOR;
	}

	/** Draws the crosshair centred on cx, cy. */
	public void draw(GuiGraphicsExtractor g, int cx, int cy) {
		int color = 0xFF000000 | COLORS[Math.floorMod(option("color", 0), COLORS.length)];
		int style = option("style", ARROW);
		if (style == ARROW) {
			arrow(g, cx, cy, color);
			return;
		}
		int len = size();
		int gap = 2;
		if (style == 0 || style == 1) {
			bar(g, cx - 1, cy - gap - len, 2, len, color);
			bar(g, cx - 1, cy + gap, 2, len, color);
			bar(g, cx - gap - len, cy - 1, len, 2, color);
			bar(g, cx + gap, cy - 1, len, 2, color);
		}
		if (style == 1 || style == 2) bar(g, cx - 1, cy - 1, 2, 2, color);
		if (style == 3) {
			int r = Math.max(3, len);
			for (int y = -r - 1; y <= r; y++) {
				for (int x = -r - 1; x <= r; x++) {
					double d = Math.sqrt((x + 0.5) * (x + 0.5) + (y + 0.5) * (y + 0.5));
					if (Math.abs(d - r) < 0.6) g.fill(cx + x, cy + y, cx + x + 1, cy + y + 1, color);
				}
			}
			bar(g, cx - 1, cy - 1, 2, 2, color);
		}
	}

	/**
	 * Thin "^" drawn in real screen pixels (not GUI pixels), so it stays thin at any GUI scale.
	 * The tip is the aiming point.
	 */
	private void arrow(GuiGraphicsExtractor g, int cx, int cy, int color) {
		double gs = Minecraft.getInstance().getWindow().getGuiScale();
		int t = gs >= 3 ? 2 : 1;
		int len = (int) Math.round(size() * gs * 0.9);
		g.pose().pushMatrix();
		g.pose().scale((float) (1 / gs), (float) (1 / gs));
		int px = (int) Math.round(cx * gs);
		int py = (int) Math.round(cy * gs);
		// Dark outline first, then the colour on top.
		for (int pass = 0; pass < 2; pass++) {
			int o = pass == 0 ? 1 : 0;
			int c = pass == 0 ? 0x90000000 : color;
			for (int i = 0; i < len; i++) {
				int y = py + i;
				g.fill(px - i - t - o, y - o, px - i + o, y + 1 + o, c);
				g.fill(px + i - o, y - o, px + i + t + o, y + 1 + o, c);
			}
		}
		g.pose().popMatrix();
	}

	private static void bar(GuiGraphicsExtractor g, int x, int y, int w, int h, int color) {
		g.fill(x - 1, y - 1, x + w + 1, y + h + 1, 0xB0000000);
		g.fill(x, y, x + w, y + h, color);
	}

	/** Small preview box used on the menu card. */
	public void preview(GuiGraphicsExtractor g, int x, int y, int w, int h) {
		for (int ty = 0; ty < h; ty += 6) {
			for (int tx = 0; tx < w; tx += 6) {
				boolean sky = ty < h / 2;
				int c = sky ? (((tx + ty) / 6) % 2 == 0 ? 0xFF5B4A7A : 0xFF634F80) : (((tx + ty) / 6) % 2 == 0 ? 0xFF4F8A3A : 0xFF467D33);
				g.fill(x + tx, y + ty, Math.min(x + tx + 6, x + w), Math.min(y + ty + 6, y + h), c);
			}
		}
		Theme.frame(g, x - 1, y - 1, w + 2, h + 2, 0x66FFB800);
		draw(g, x + w / 2, y + h / 2);
	}
}
