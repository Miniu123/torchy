package pl.torchy.client.screen;

import java.util.Locale;
import java.util.Map;
import java.util.WeakHashMap;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractButton;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.components.Renderable;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;
import pl.torchy.client.Theme;
import pl.torchy.client.hud.Modules;

/**
 * Torchy look for the game's waiting screens (connecting, loading the world, saving, disconnected):
 * the night scene, a card with the animated torch, the status and a progress bar. The vanilla screens
 * keep doing the work; the mixins only swap what is drawn and dress their buttons.
 */
public final class TorchyLoading {
	private static final String[] TIPS = {
		"Prawy Shift otwiera mody Torchy.",
		"W edytorze HUD kółko myszy zmienia rozmiar elementu.",
		"Pod klawiszem C działa przybliżenie (Zoom).",
		"B zapisuje punkt nawigacyjny w miejscu, w którym stoisz.",
		"K włącza i wyłącza podgląd klawiszy.",
		"Wygląd tych ekranów zmienisz w Torchy Theme → Inne ekrany.",
		"Shift + strzałki zmieniają kolejność serwerów na liście.",
		"Ustawienia Torchy otworzysz też z menu pauzy (Esc).",
	};
	private static final Map<Object, Long> OPENED = new WeakHashMap<>();
	private static final Map<Object, float[]> HOVER = new WeakHashMap<>();

	/** Name and address of the server being joined, shown on the connecting card. */
	public static @Nullable String connectingTo;

	private TorchyLoading() {
	}

	public static boolean themed() {
		return Modules.THEME.torchyScreens();
	}

	/** Card position for a waiting screen: x, y, w, h. */
	public static int[] card(int width, int height, boolean withButton) {
		int w = Math.min(width - 20, 290);
		int h = withButton ? 152 : 124;
		return new int[] {(width - w) / 2, Math.max(4, (height - h) / 2 - 8), w, h};
	}

	private static long opened(Object screen) {
		return OPENED.computeIfAbsent(screen, s -> System.currentTimeMillis());
	}

	/**
	 * Draws the whole waiting screen. {@code progress} 0..1, or below 0 for "unknown" (a running bar).
	 * {@code sub} is an optional small line under the status (e.g. the server address).
	 */
	public static void draw(Screen screen, GuiGraphicsExtractor g, Font font, String title, @Nullable Component status, @Nullable String sub,
		float progress, boolean withButton) {
		int width = screen.width;
		int height = screen.height;
		TorchyTitleScreen.drawScene(g, width, height);
		g.fill(0, 0, width, height, 0x66060712);

		long opened = opened(screen);
		int[] c = card(width, height, withButton);
		int x = c[0];
		int y = c[1];
		int w = c[2];
		int h = c[3];
		Anim.beginOpen(g, opened, x + w / 2, y + h / 2, 0);
		Theme.box(g, x, y, w, h, 0xF213182E);
		Theme.frame(g, x, y, w, h, 0x40FFB800);
		Theme.topEdge(g, x, y, w);

		// Torch with a breathing glow and embers.
		double t = System.currentTimeMillis() / 1000.0;
		int tx = x + w / 2 - 12;
		int ty = y + 12;
		double pulse = Math.sin(t * 3) * 0.5 + 0.5;
		for (int r = 4; r >= 1; r--) {
			int rad = r * 5 + (int) Math.round(pulse * 2);
			Theme.box(g, tx + 12 - rad, ty + 14 - rad, rad * 2, rad * 2, Theme.withAlpha(0xFF9A3C, 8 + (4 - r) * 7));
		}
		Theme.torch(g, tx, ty, 2);
		for (int i = 0; i < 9; i++) {
			double life = (t * 0.6 + i / 9.0) % 1.0;
			int ex = tx + 12 + (int) (Math.sin(t * 2.4 + i * 1.9) * 9 * life);
			int ey = ty + 4 - (int) (life * 22);
			g.fill(ex, ey, ex + 1, ey + 1, Theme.withAlpha(i % 3 == 0 ? 0xFFD166 : 0xFF8A2A, (int) ((1 - life) * 230)));
		}

		// Title (spaced capitals), status and progress.
		int line = ty + 56;
		String caps = title.toUpperCase(Locale.ROOT);
		int tw = spacedWidth(font, caps);
		spaced(g, font, caps, x + (w - tw) / 2, line, 0xFFF4EFE6);
		line += 14;
		if (status != null) {
			g.centeredText(font, Theme.fit(font, status.getString(), w - 20), x + w / 2, line, Theme.TEXT);
		}
		line += 12;
		if (sub != null) g.centeredText(font, Theme.fit(font, sub, w - 20), x + w / 2, line, Theme.MUTED);
		int barY = y + h - (withButton ? 44 : 18);
		int barW = w - 40;
		Theme.progress(g, x + 20, barY, barW, 6, progress);
		if (progress >= 0) {
			String pct = Math.round(Anim.clamp01(progress) * 100) + "%";
			g.text(font, pct, x + w - 20 - font.width(pct), barY - 11, Theme.GOLD, false);
		} else {
			Theme.spinner(g, x + w - 26, barY - 7);
		}
		Anim.fadeCover(g, opened, x, y, w, h, 0x13182E, 0);
		Anim.endOpen(g);

		// A rotating tip at the bottom, fading between tips.
		long now = System.currentTimeMillis();
		int idx = (int) (now / 6000 % TIPS.length);
		float phase = (now % 6000) / 6000F;
		float alpha = Math.min(Anim.clamp01(phase * 8), Anim.clamp01((1 - phase) * 8));
		String tip = "Wskazówka: " + TIPS[idx];
		int a = Math.max(0x08, Math.round(alpha * 0xD0));
		g.centeredText(font, tip, width / 2, height - 18, Theme.withAlpha(0xC9C3B6, a));
	}

	private static void spaced(GuiGraphicsExtractor g, Font font, String text, int x, int y, int color) {
		int cx = x;
		for (int i = 0; i < text.length(); ) {
			int cp = text.codePointAt(i);
			String s = new String(Character.toChars(cp));
			g.text(font, s, cx, y, color, true);
			cx += font.width(s) + 2;
			i += Character.charCount(cp);
		}
	}

	private static int spacedWidth(Font font, String text) {
		int w = 0;
		for (int i = 0; i < text.length(); ) {
			int cp = text.codePointAt(i);
			w += font.width(new String(Character.toChars(cp))) + 2;
			i += Character.charCount(cp);
		}
		return Math.max(0, w - 2);
	}

	/** Moves every button of the screen to the bottom of the card (one row, centred). */
	public static void placeButtons(Screen screen, boolean withButton) {
		int[] c = card(screen.width, screen.height, withButton);
		var buttons = screen.children().stream().filter(l -> l instanceof AbstractButton).map(l -> (AbstractButton) l).toList();
		if (buttons.isEmpty()) return;
		int gap = 4;
		int bw = Math.min(130, (c[2] - 24 - gap * (buttons.size() - 1)) / buttons.size());
		int total = bw * buttons.size() + gap * (buttons.size() - 1);
		int bx = c[0] + (c[2] - total) / 2;
		for (AbstractButton b : buttons) {
			b.setX(bx);
			b.setY(c[1] + c[3] - 28);
			b.setWidth(bw);
			b.setHeight(18);
			bx += bw + gap;
		}
	}

	/**
	 * Draws the screen's widgets: buttons in the Torchy style (the vanilla buttons still handle the
	 * clicks), everything else as usual. The first button is orange when {@code primaryFirst}.
	 */
	public static void dressWidgets(Screen screen, GuiGraphicsExtractor g, int mx, int my, float a, boolean primaryFirst) {
		boolean first = true;
		long now = System.currentTimeMillis();
		for (GuiEventListener l : screen.children()) {
			if (l instanceof AbstractButton b) {
				if (!b.visible) continue;
				boolean over = mx >= b.getX() && my >= b.getY() && mx < b.getX() + b.getWidth() && my < b.getY() + b.getHeight();
				float[] hv = HOVER.computeIfAbsent(b, k -> new float[] {0, now});
				float dt = Math.min(0.1F, (now - hv[1]) / 1000F);
				hv[1] = now;
				hv[0] = (over || b.isFocused()) && b.isActive() ? Math.min(1, hv[0] + dt / 0.12F) : Math.max(0, hv[0] - dt / 0.12F);
				Theme.ButtonStyle style = primaryFirst && first ? Theme.ButtonStyle.PRIMARY : Theme.ButtonStyle.NORMAL;
				Theme.button(g, Minecraft.getInstance().font, b.getMessage().getString(), b.getX(), b.getY(), b.getWidth(), b.getHeight(), style,
					b.isActive(), Anim.easeOut(hv[0]));
				first = false;
			} else if (l instanceof Renderable r && (!(l instanceof AbstractWidget w) || w.visible)) {
				r.extractRenderState(g, mx, my, a);
			}
		}
	}

	/** Card around all widgets of a screen (for the disconnected screen): x, y, w, h. */
	public static int[] around(Screen screen, int pad) {
		int x0 = Integer.MAX_VALUE;
		int y0 = Integer.MAX_VALUE;
		int x1 = Integer.MIN_VALUE;
		int y1 = Integer.MIN_VALUE;
		for (GuiEventListener l : screen.children()) {
			if (l instanceof AbstractWidget w && w.visible) {
				x0 = Math.min(x0, w.getX());
				y0 = Math.min(y0, w.getY());
				x1 = Math.max(x1, w.getX() + w.getWidth());
				y1 = Math.max(y1, w.getY() + w.getHeight());
			}
		}
		if (x0 == Integer.MAX_VALUE) return new int[] {screen.width / 2 - 100, screen.height / 2 - 40, 200, 80};
		int w = Math.max(220, x1 - x0 + pad * 2);
		int cx = (x0 + x1) / 2;
		return new int[] {cx - w / 2, y0 - pad - 26, w, y1 - y0 + pad * 2 + 26};
	}

	/** Draws the "disconnected" card behind the screen's widgets. */
	public static void drawDisconnected(Screen screen, GuiGraphicsExtractor g, Font font) {
		TorchyTitleScreen.drawScene(g, screen.width, screen.height);
		g.fill(0, 0, screen.width, screen.height, 0x80060712);
		int[] c = around(screen, 12);
		long opened = opened(screen);
		float e = Anim.easeOutBack(Anim.progress(opened, 360));
		int shake = Anim.progress(opened, 420) < 1 ? (int) Math.round(Math.sin(System.currentTimeMillis() / 18.0) * 3 * (1 - Anim.progress(opened, 420))) : 0;
		g.pose().pushMatrix();
		g.pose().translate(c[0] + c[2] / 2F + shake, c[1] + c[3] / 2F);
		float s = 0.9F + 0.1F * e;
		g.pose().scale(s, s);
		g.pose().translate(-(c[0] + c[2] / 2F), -(c[1] + c[3] / 2F));
		Theme.box(g, c[0], c[1], c[2], c[3], 0xF213182E);
		Theme.frame(g, c[0], c[1], c[2], c[3], 0x55E8394D);
		g.fill(c[0] + 1, c[1], c[0] + c[2] - 1, c[1] + 2, Theme.RED);
		// Torch that went out: no flame, a little smoke.
		int tx = c[0] + 10;
		int ty = c[1] + 6;
		double t = System.currentTimeMillis() / 1000.0;
		g.fill(tx + 4, ty + 6, tx + 8, ty + 18, 0xFF7A4E2C);
		g.fill(tx + 3, ty + 4, tx + 9, ty + 7, 0xFF3F2A1A);
		for (int i = 0; i < 5; i++) {
			double life = (t * 0.5 + i / 5.0) % 1.0;
			int sx = tx + 6 + (int) (Math.sin(t * 1.6 + i) * 3 * life);
			int sy = ty + 3 - (int) (life * 14);
			g.fill(sx, sy, sx + 2, sy + 2, Theme.withAlpha(0x9AA0BD, (int) ((1 - life) * 140)));
		}
		g.text(font, "ROZŁĄCZONO", tx + 18, ty + 6, 0xFFFF8A96, false);
		g.pose().popMatrix();
	}
}
