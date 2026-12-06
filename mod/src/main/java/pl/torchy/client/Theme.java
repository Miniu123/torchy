package pl.torchy.client;

import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import pl.torchy.client.hud.Modules;

/** Torchy Theme: navy, orange and gold, plus the small drawing helpers shared by the HUD and the menu. */
public final class Theme {
	public static final int NAVY = 0xFF0D1021;
	public static final int NAVY2 = 0xFF13182E;
	public static final int ORANGE = 0xFFFF8A00;
	public static final int GOLD = 0xFFFFB800;
	public static final int TEXT = 0xFFECE6DC;
	public static final int MUTED = 0xFF9AA0BD;
	public static final int GREEN = 0xFF7CE38B;
	public static final int RED = 0xFFE8394D;
	public static final int LINE = 0x24FFFFFF;
	public static final int GOLD_LINE = 0x80FFB800;

	private Theme() {
	}

	public static int withAlpha(int argb, int alpha) {
		return (alpha & 0xFF) << 24 | (argb & 0xFFFFFF);
	}

	/** Rectangle with cut corners (pixel "rounding"). */
	public static void box(GuiGraphicsExtractor g, int x, int y, int w, int h, int color) {
		if (w <= 2 || h <= 2) {
			g.fill(x, y, x + w, y + h, color);
			return;
		}
		g.fill(x + 1, y, x + w - 1, y + 1, color);
		g.fill(x, y + 1, x + w, y + h - 1, color);
		g.fill(x + 1, y + h - 1, x + w - 1, y + h, color);
	}

	/** 1 px outline following {@link #box}. */
	public static void frame(GuiGraphicsExtractor g, int x, int y, int w, int h, int color) {
		g.fill(x + 1, y, x + w - 1, y + 1, color);
		g.fill(x + 1, y + h - 1, x + w - 1, y + h, color);
		g.fill(x, y + 1, x + 1, y + h - 1, color);
		g.fill(x + w - 1, y + 1, x + w, y + h - 1, color);
	}

	/** Background alpha of HUD panels, from the Torchy Theme transparency slider. */
	public static int panelAlpha() {
		return Math.round(255 * (1 - Modules.THEME.transparency()));
	}

	/** Background of keys, slots and other small boxes inside panels: a bit denser than the panel. */
	public static int keyColor() {
		return withAlpha(NAVY, Math.min(255, 50 + panelAlpha()));
	}

	/** HUD panel background; the frame stays visible even when the background is see-through. */
	public static void panel(GuiGraphicsExtractor g, int x, int y, int w, int h) {
		box(g, x, y, w, h, withAlpha(NAVY, panelAlpha()));
		frame(g, x, y, w, h, panelAlpha() < 0x60 ? 0x40FFFFFF : LINE);
	}

	/** Panel title: gold bar + uppercase label. Returns the height used. */
	public static int title(GuiGraphicsExtractor g, Font font, String text, int x, int y, int w) {
		g.fill(x + 4, y + 4, x + 6, y + 12, GOLD);
		g.text(font, text, x + 9, y + 4, TEXT, true);
		g.fill(x + 3, y + 15, x + w - 3, y + 16, 0x14FFFFFF);
		return 17;
	}

	/** On/off switch, 20×10. */
	public static void toggle(GuiGraphicsExtractor g, int x, int y, boolean on) {
		box(g, x, y, 20, 10, on ? ORANGE : 0xFF3A3F5C);
		if (on) g.fill(x + 10, y + 1, x + 19, y + 9, GOLD);
		int kx = on ? x + 11 : x + 1;
		box(g, kx, y + 1, 8, 8, 0xFFFFF7E6);
	}

	/** Slider track with a knob; frac 0..1. */
	public static void slider(GuiGraphicsExtractor g, int x, int y, int w, float frac) {
		frac = Math.max(0, Math.min(1, frac));
		g.fill(x, y + 2, x + w, y + 5, 0x22FFFFFF);
		int fx = x + Math.round((w - 1) * frac);
		g.fill(x, y + 2, fx, y + 5, ORANGE);
		g.fill(x + (fx - x) / 2, y + 2, fx, y + 5, GOLD);
		box(g, fx - 3, y, 7, 7, ORANGE);
		g.fill(fx - 2, y + 1, fx + 3, y + 6, 0xFFFFF7E6);
	}

	/** Text cut to {@code max} pixels with "…" when it does not fit. */
	public static String fit(Font font, String text, int max) {
		if (font.width(text) <= max) return text;
		String cut = font.plainSubstrByWidth(text, Math.max(0, max - font.width("…"))).stripTrailing();
		if (cut.endsWith(",") || cut.endsWith("·") || cut.endsWith("&")) cut = cut.substring(0, cut.length() - 1).stripTrailing();
		return cut + "…";
	}

	/** Small gold-bordered label like "skrót: K". Returns its width. */
	public static int chip(GuiGraphicsExtractor g, Font font, String text, int x, int y) {
		int w = font.width(text) + 6;
		box(g, x, y, w, 11, 0x1FFFB800);
		frame(g, x, y, w, 11, 0x66FFB800);
		g.text(font, text, x + 3, y + 2, GOLD, false);
		return w;
	}

	// The Torchy torch (same pixels as the launcher logo), 12×24.
	private static final String[] TORCH = {
		"......o.....", ".....oo.....", ".....oyo....", "....oyyo.oo.", "....oyfyoo..", "...oyffyyo..", "...oyfwfyo..",
		"..royfwfyor.", "..royfwwfyr.", "..rryffyyrr.", "...ryyyyyr..", ".tttttttttt.", "..hhhhhhhh..", "...BBBBBB...",
		"....bbbb....", "....BBbb....", "....bbbb....", "....bbBB....", "....bbbb....", ".....bb.....", ".....BB.....",
		".....bb.....", ".....bb.....", "....tttt....",
	};

	private static int torchColor(char c) {
		return switch (c) {
			case 'o' -> 0xFFFF7A2A;
			case 'y' -> 0xFFFFB347;
			case 'f' -> 0xFFFFD166;
			case 'w' -> 0xFFFFF1C4;
			case 'r' -> 0xFFE8394D;
			case 't' -> 0xFFD2A676;
			case 'h' -> 0xFF8F6B46;
			case 'b' -> 0xFF7A4E2C;
			case 'B' -> 0xFF3F2A1A;
			default -> 0;
		};
	}

	/** Draws the torch; {@code scale} is pixels per torch pixel (1 = 12×24). */
	public static void torch(GuiGraphicsExtractor g, int x, int y, int scale) {
		for (int row = 0; row < TORCH.length; row++) {
			String line = TORCH[row];
			int col = 0;
			while (col < line.length()) {
				char c = line.charAt(col);
				int end = col + 1;
				while (end < line.length() && line.charAt(end) == c) end++;
				int color = torchColor(c);
				if (color != 0) g.fill(x + col * scale, y + row * scale, x + end * scale, y + (row + 1) * scale, color);
				col = end;
			}
		}
	}
}
