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
		toggle(g, x, y, on ? 1 : 0);
	}

	/** Animated on/off switch: {@code t} 0 = off, 1 = on; the knob slides and the track fills with colour. */
	public static void toggle(GuiGraphicsExtractor g, int x, int y, float t) {
		t = Anim.clamp01(t);
		box(g, x, y, 20, 10, Anim.mix(0xFF3A3F5C, ORANGE, t));
		int kx = x + 1 + Math.round(10 * t);
		// Gold fill behind the knob grows with it.
		if (kx > x + 2) g.fill(x + 1, y + 1, kx, y + 9, withAlpha(GOLD, Math.round(255 * t)));
		box(g, kx, y + 1, 8, 8, 0xFFFFF7E6);
		// The knob squashes a little while moving.
		if (t > 0.05F && t < 0.95F) g.fill(kx + 2, y + 3, kx + 6, y + 7, 0x30FFB800);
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

	public static final int INK = 0xFF2A1404;

	/** Button looks: orange call to action, navy normal, red for leaving/deleting. */
	public enum ButtonStyle { PRIMARY, NORMAL, DANGER }

	/**
	 * Button in the Torchy style. {@code hover} is the smooth 0..1 hover amount (see {@link Anim.Hover}):
	 * colours blend, a gold accent grows on the left and a light streak runs over the orange buttons.
	 */
	public static void button(GuiGraphicsExtractor g, Font font, String label, int x, int y, int w, int h, ButtonStyle style, boolean active, float hover) {
		int ty = y + (h - 8) / 2;
		if (!active) {
			box(g, x, y, w, h, 0x14FFFFFF);
			frame(g, x, y, w, h, 0x0FFFFFFF);
			g.centeredText(font, fit(font, label, w - 6), x + w / 2, ty, 0xFF5F6483);
			return;
		}
		switch (style) {
			case PRIMARY -> {
				box(g, x, y, w, h, Anim.mix(ORANGE, GOLD, hover));
				g.fill(x + 1, y + 1, x + w - 1, y + h / 2, Anim.mix(GOLD, 0xFFFFD76A, hover));
				frame(g, x, y, w, h, Anim.mix(0x66FFE8B0, 0xCCFFF1C4, hover));
				if (hover > 0) {
					// Light streak sweeping across.
					long period = 1100;
					float p = (System.currentTimeMillis() % period) / (float) period;
					int sx = x - 10 + Math.round((w + 20) * p);
					int a = Math.round(0x50 * hover);
					for (int i = 0; i < 6; i++) {
						int cx = sx + i - 3;
						if (cx > x && cx < x + w - 1) g.fill(cx, y + 1, cx + 1, y + h - 1, withAlpha(0xFFFFFF, a - Math.abs(i - 3) * (a / 4)));
					}
				}
				g.centeredText(font, fit(font, label, w - 6), x + w / 2, ty, INK);
			}
			case NORMAL, DANGER -> {
				boolean danger = style == ButtonStyle.DANGER;
				box(g, x, y, w, h, Anim.mix(0xD924273E, danger ? 0xF24A1E2C : 0xF2343754, hover));
				frame(g, x, y, w, h, Anim.mix(0x1FFFFFFF, danger ? 0xAAE8394D : 0x99FFB800, hover));
				int bar = Math.round((h - 6) * hover);
				if (bar > 0) {
					int mid = y + h / 2;
					g.fill(x + 1, mid - bar / 2, x + 3, mid - bar / 2 + bar, danger ? RED : GOLD);
				}
				int color = Anim.mix(TEXT, danger ? 0xFFFF8A96 : 0xFFFFFFFF, hover);
				g.centeredText(font, fit(font, label, w - 8), x + w / 2 + Math.round(hover), ty, color);
			}
		}
	}

	/** Animated loading spinner: eight pixel blocks running in a ring, trailing in theme colours. */
	public static void spinner(GuiGraphicsExtractor g, int cx, int cy) {
		int[][] pos = {{0, -6}, {4, -4}, {6, 0}, {4, 4}, {0, 6}, {-4, 4}, {-6, 0}, {-4, -4}};
		int head = (int) (System.currentTimeMillis() / 90 % 8);
		for (int i = 0; i < 8; i++) {
			int age = Math.floorMod(head - i, 8);
			int color = age == 0 ? 0xFFFFF1C4 : age == 1 ? GOLD : age == 2 ? ORANGE : withAlpha(ORANGE, Math.max(0x20, 0xA0 - age * 0x18));
			g.fill(cx + pos[i][0] - 1, cy + pos[i][1] - 1, cx + pos[i][0] + 1, cy + pos[i][1] + 1, color);
		}
	}

	/** Progress bar with an orange-gold fill and a moving shine; {@code frac < 0} = unknown (a running segment). */
	public static void progress(GuiGraphicsExtractor g, int x, int y, int w, int h, float frac) {
		box(g, x, y, w, h, 0x40000000);
		frame(g, x, y, w, h, 0x26FFFFFF);
		int ix = x + 1;
		int iw = w - 2;
		long now = System.currentTimeMillis();
		if (frac < 0) {
			float p = (now % 1400) / 1400F;
			float tri = p < 0.5F ? p * 2 : 2 - p * 2;
			int seg = Math.max(12, iw / 4);
			int sx = ix + Math.round((iw - seg) * Anim.easeOut(tri) * 0.5F + (iw - seg) * tri * 0.5F);
			g.fillGradient(sx, y + 1, sx + seg, y + h - 1, GOLD, ORANGE);
			return;
		}
		int fw = Math.round(iw * Anim.clamp01(frac));
		if (fw <= 0) return;
		g.fill(ix, y + 1, ix + fw, y + h - 1, ORANGE);
		g.fill(ix, y + 1, ix + fw, y + 1 + Math.max(1, (h - 2) / 2), GOLD);
		int shine = ix + (int) (now / 6 % (iw + 30)) - 15;
		for (int i = 0; i < 8; i++) {
			int sx = shine + i;
			if (sx >= ix && sx < ix + fw) g.fill(sx, y + 1, sx + 1, y + h - 1, withAlpha(0xFFFFFF, 0x40 - Math.abs(i - 4) * 0x0C));
		}
		g.fill(ix + fw - 1, y + 1, ix + fw, y + h - 1, 0xFFFFF1C4);
	}

	/** The coloured top edge of Torchy windows (orange, gold, red), drawn over {@code w} px. */
	public static void topEdge(GuiGraphicsExtractor g, int x, int y, int w) {
		g.fill(x + 1, y, x + w / 3, y + 1, ORANGE);
		g.fill(x + w / 3, y, x + w * 2 / 3, y + 1, GOLD);
		g.fill(x + w * 2 / 3, y, x + w - 1, y + 1, RED);
		// A spark running along the edge.
		int p = (int) (System.currentTimeMillis() / 8 % Math.max(1, w + 60)) - 30;
		for (int i = 0; i < 16; i++) {
			int sx = x + p + i;
			if (sx > x && sx < x + w - 1) g.fill(sx, y, sx + 1, y + 1, withAlpha(0xFFF1C4, 0xF0 - Math.abs(i - 8) * 0x1C));
		}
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
