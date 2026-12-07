package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import com.mojang.realmsclient.RealmsMainScreen;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.SharedConstants;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.CreditsAndAttributionScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.multiplayer.SafetyScreen;
import net.minecraft.client.gui.screens.options.AccessibilityOptionsScreen;
import net.minecraft.client.gui.screens.options.LanguageSelectScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Mth;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;
import pl.torchy.client.TorchyClient;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.hud.Module;
import pl.torchy.client.hud.Modules;

/**
 * The Torchy main menu, styled like the Torchy launcher: night sky over pixel
 * hills, the torch logo, a "GRAJ" panel and quick module tiles.
 */
public final class TorchyTitleScreen extends TitleScreen {
	private static final int INK = 0xFF2A1404;
	private static final int BTN = 0xD924273E;
	private static final int BTN_HOVER = 0xF2343754;

	private final List<Hit> hits = new ArrayList<>();
	private @Nullable Component tooltip;
	private final Anim.Hover hover = new Anim.Hover();
	/** First time this menu was shown in this game session: the entrance animation plays once. */
	private static long opened;

	private record Hit(int x, int y, int w, int h, Runnable action, String label) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	public TorchyTitleScreen() {
		super(false);
	}

	@Override
	protected void init() {
		// Everything is drawn and handled by this screen; no vanilla widgets.
		if (opened == 0) opened = System.currentTimeMillis();
	}

	@Override
	public void tick() {
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public boolean shouldCloseOnEsc() {
		return false;
	}

	// ---- scene ----

	private static int hash(int n) {
		n = (n ^ 61) ^ (n >>> 16);
		n *= 9;
		n ^= n >>> 4;
		n *= 0x27d4eb2d;
		n ^= n >>> 15;
		return n & 0x7FFFFFFF;
	}

	private static int hill(int x, float freq, float amp, float phase, int base) {
		double v = Math.sin(x * freq + phase) * amp + Math.sin(x * freq * 2.3 + phase * 1.7) * amp * 0.35;
		return base - (int) Math.round(v / 4) * 4;
	}

	/** Night sky, moon, three layers of pixel hills, a torch and fireflies (also used behind the mods menu). */
	public static void drawScene(GuiGraphicsExtractor g, int w, int h) {
		double t = System.currentTimeMillis() / 1000.0;
		g.fillGradient(0, 0, w, h, 0xFF060812, 0xFF1A2046);

		// Stars.
		int stars = w * h / 900;
		for (int i = 0; i < stars; i++) {
			int x = hash(i * 7 + 1) % Math.max(1, w);
			int y = hash(i * 13 + 5) % Math.max(1, (int) (h * 0.62));
			double tw = Math.sin(t * (0.6 + (hash(i) % 100) / 60.0) + i) * 0.5 + 0.5;
			int a = 0x50 + (int) (tw * 0xA0);
			int s = i % 11 == 0 ? 2 : 1;
			g.fill(x, y, x + s, y + s, Theme.withAlpha(i % 5 == 0 ? 0xFFE7B0 : 0xFFFFFF, a));
		}

		// Moon with craters.
		int ms = Math.max(16, h / 14) / 2 * 2;
		int mx = (int) (w * 0.80);
		int my = (int) (h * 0.10);
		g.fill(mx - 2, my - 2, mx + ms + 2, my + ms + 2, 0x18FFF1C4);
		Theme.box(g, mx, my, ms, ms, 0xFFF2EBC9);
		int c = ms / 8;
		g.fill(mx + c * 2, my + c * 2, mx + c * 4, my + c * 4, 0xFFD6CDA4);
		g.fill(mx + c * 5, my + c * 4, mx + c * 6, my + c * 5, 0xFFD6CDA4);
		g.fill(mx + c * 3, my + c * 5, mx + c * 5, my + c * 7, 0xFFD6CDA4);

		// Shooting star every few seconds, from a different spot each time.
		long cycle = (long) (t / 6.5);
		double sp = t / 6.5 - cycle;
		if (sp < 0.16) {
			double k = sp / 0.16;
			int sx0 = (int) (w * 0.1) + hash((int) cycle * 17 + 3) % Math.max(1, (int) (w * 0.6));
			int sy0 = (int) (h * 0.04) + hash((int) cycle * 29 + 1) % Math.max(1, (int) (h * 0.2));
			int len = Math.max(40, w / 6);
			for (int i = 0; i < 14; i++) {
				double f = k - i * 0.025;
				if (f < 0) break;
				int px = sx0 + (int) (f * len * 2);
				int py = sy0 + (int) (f * len * 0.7);
				int a = (int) ((1 - i / 14.0) * (1 - k * 0.6) * 230);
				g.fill(px, py, px + (i == 0 ? 2 : 1), py + (i == 0 ? 2 : 1), Theme.withAlpha(i < 2 ? 0xFFF7E6 : 0xFFD76A, a));
			}
		}

		// Slow pixel clouds drifting past the moon.
		for (int i = 0; i < 3; i++) {
			int cw = 40 + hash(i * 5 + 2) % 50;
			int span = w + cw * 2;
			int cx = (int) ((t * (4 + i * 2) + hash(i * 11) % span) % span) - cw;
			int cy = (int) (h * (0.08 + i * 0.07));
			int col = Theme.withAlpha(0x2A3157, 0x55 - i * 0x10);
			g.fill(cx, cy + 4, cx + cw, cy + 10, col);
			g.fill(cx + cw / 5, cy, cx + cw * 3 / 5, cy + 4, col);
			g.fill(cx + cw / 2, cy + 2, cx + cw * 4 / 5, cy + 4, col);
		}

		// Hills: far, middle (with pines), near (grass and dirt).
		int far = (int) (h * 0.66);
		for (int x = 0; x < w; x += 4) {
			int top = hill(x, 0.011F, h * 0.07F, 1.3F, far);
			g.fill(x, top, x + 4, h, 0xFF131A33);
		}
		int mid = (int) (h * 0.74);
		for (int x = 0; x < w; x += 4) {
			int top = hill(x, 0.017F, h * 0.05F, 4.1F, mid);
			g.fill(x, top, x + 4, h, 0xFF0F1A24);
			g.fill(x, top, x + 4, top + 2, 0xFF1C3226);
		}
		for (int i = 0; i < 9; i++) {
			int px = hash(i * 31 + 7) % Math.max(1, w);
			px -= px % 4;
			int base = hill(px, 0.017F, h * 0.05F, 4.1F, mid);
			int ph = 10 + hash(i * 17) % 10;
			for (int r = 0; r < ph; r += 2) {
				int half = (r / 2 + 1) / 2 * 2;
				g.fill(px - half, base - ph + r, px + half + 2, base - ph + r + 2, 0xFF0C1620);
			}
			g.fill(px, base - 2, px + 2, base, 0xFF2A1A12);
		}
		int near = (int) (h * 0.84);
		for (int x = 0; x < w; x += 4) {
			int top = hill(x, 0.009F, h * 0.035F, 2.4F, near);
			g.fill(x, top, x + 4, h, 0xFF1D1511);
			g.fill(x, top, x + 4, top + 3, 0xFF2F4A2B);
			g.fill(x, top + 3, x + 4, top + 4, 0xFF22381F);
			if (hash(x * 3) % 7 == 0) g.fill(x, top + 8 + hash(x) % 10, x + 2, top + 10 + hash(x) % 10, 0xFF150F0C);
		}

		// Torch on the near hill with a soft glow.
		int tx = (int) (w * 0.70);
		tx -= tx % 4;
		int ty = hill(tx, 0.009F, h * 0.035F, 2.4F, near) - 24;
		double flick = Math.sin(t * 9) * 0.5 + Math.sin(t * 13.7) * 0.5;
		for (int r = 4; r >= 1; r--) {
			int rad = r * 9 + (int) (flick * 2);
			g.fill(tx + 6 - rad, ty + 6 - rad, tx + 6 + rad, ty + 6 + rad, Theme.withAlpha(0xFF9A3C, 10 + (4 - r) * 6));
		}
		Theme.torch(g, tx, ty, 1);
		// Embers rising from the flame.
		for (int i = 0; i < 10; i++) {
			double life = (t * 0.45 + i / 10.0) % 1.0;
			int ex = tx + 6 + (int) (Math.sin(t * 2.1 + i * 1.7) * 7 * life);
			int ey = ty + 2 - (int) (life * 46);
			int a = (int) ((1 - life) * 220);
			g.fill(ex, ey, ex + 1, ey + 1, Theme.withAlpha(i % 3 == 0 ? 0xFFD166 : 0xFF8A2A, a));
		}

		// Fireflies.
		for (int i = 0; i < 16; i++) {
			double fx = hash(i * 41 + 3) % Math.max(1, w) + Math.sin(t * 0.4 + i) * 14;
			double fy = h * 0.55 + hash(i * 23 + 9) % Math.max(1, (int) (h * 0.35)) + Math.cos(t * 0.6 + i * 2) * 8;
			double blink = Math.sin(t * 1.7 + i * 1.3);
			if (blink < -0.2) continue;
			int a = (int) (0x60 + blink * 0x9F);
			g.fill((int) fx, (int) fy, (int) fx + 2, (int) fy + 2, Theme.withAlpha(0xFFD76A, Mth.clamp(a, 0, 255)));
		}
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		drawScene(g, width, height);
	}

	// ---- UI ----

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		hits.clear();
		tooltip = null;
		hover.frame();
		boolean small = width < 520;
		float logoIn = Anim.easeOut(Anim.progress(opened, 420));
		g.pose().pushMatrix();
		g.pose().translate(0, -(1 - logoIn) * 20);

		// Logo.
		int lx = 14;
		int ly = 10;
		int logoScale = small ? 2 : 3;
		Theme.torch(g, lx, ly + (logoScale == 3 ? 2 : 0), 1);
		g.pose().pushMatrix();
		g.pose().translate(lx + 16, ly + 3);
		g.pose().scale(logoScale, logoScale);
		g.text(font, "TORCHY", 0, 0, 0xFFF4EFE6, true);
		g.pose().popMatrix();
		int logoRight = lx + 16 + font.width("TORCHY") * logoScale;
		g.text(font, "CLIENT " + TorchyClient.version(), logoRight + 6, ly + 4, Theme.GOLD, false);
		g.text(font, "FOR JAVA EDITION", logoRight + 6, ly + 4 + 10, Theme.MUTED, false);

		// Account chip.
		String name = minecraft.getUser().getName();
		int aw = font.width(name) + 22;
		int ax = width - aw - 14;
		Theme.box(g, ax, 12, aw, 22, 0xC00D1021);
		Theme.frame(g, ax, 12, aw, 22, 0x1CFFC480);
		Theme.box(g, ax + 7, 20, 6, 6, Theme.GREEN);
		g.text(font, name, ax + 16, 19, Theme.TEXT, false);

		g.pose().popMatrix();

		int top = ly + 40;
		int bottom = height - 22;
		// The rail slides in from the left, the play panel rises, the status bar comes up last.
		float railIn = Anim.easeOut(Anim.progress(opened, 420, 120));
		g.pose().pushMatrix();
		g.pose().translate(-(1 - railIn) * 40, 0);
		int railW = sideRail(g, top, bottom, small, mouseX, mouseY);
		g.pose().popMatrix();
		float playIn = Anim.easeOutBack(Anim.progress(opened, 480, 220));
		g.pose().pushMatrix();
		g.pose().translate(0, (1 - playIn) * 30);
		playColumn(g, 14 + railW + 12, top, bottom, mouseX, mouseY);
		g.pose().popMatrix();
		float barIn = Anim.easeOut(Anim.progress(opened, 360, 420));
		g.pose().pushMatrix();
		g.pose().translate(0, (1 - barIn) * 16);
		statusBar(g, mouseX, mouseY);
		g.pose().popMatrix();
		if (tooltip != null) g.setTooltipForNextFrame(font, font.split(tooltip, 200), mouseX, mouseY);
	}

	private static void panel(GuiGraphicsExtractor g, int x, int y, int w, int h, boolean warmTop) {
		Theme.box(g, x, y, w, h, 0xC70D0F1D);
		Theme.frame(g, x, y, w, h, 0x1CFFC480);
		if (warmTop) {
			g.fill(x + 1, y, x + w / 2, y + 2, Theme.ORANGE);
			g.fill(x + w / 2, y, x + w - 1, y + 2, Theme.RED);
		}
	}

	private void eyebrow(GuiGraphicsExtractor g, String text, int x, int y) {
		int cx = x;
		for (char ch : text.toCharArray()) {
			String s = String.valueOf(ch);
			g.text(font, s, cx, y, 0xFFC9C3B6, false);
			cx += font.width(s) + 2;
		}
	}

	private int eyebrowWidth(String text) {
		int w = 0;
		for (char ch : text.toCharArray()) w += font.width(String.valueOf(ch)) + 2;
		return w - 2;
	}

	// ---- settings rail (left) ----

	private int sideRail(GuiGraphicsExtractor g, int top, int bottom, boolean small, int mx, int my) {
		String[][] items = {
			{"theme", "Mody Torchy", "mods"},
			{"gear", "Opcje", "options"},
			{"globe", "Język", "language"},
			{"access", "Dostępność", "accessibility"},
			{"quit", "Wyjdź z gry", "quit"},
		};
		Runnable[] actions = {
			() -> minecraft.gui.setScreen(new TorchyMenuScreen(this)),
			() -> minecraft.gui.setScreen(new OptionsScreen(this, minecraft.options)),
			() -> minecraft.gui.setScreen(new LanguageSelectScreen(this, minecraft.options, minecraft.getLanguageManager())),
			() -> minecraft.gui.setScreen(new AccessibilityOptionsScreen(this, minecraft.options)),
			minecraft::stop,
		};
		int rw = small ? 32 : 132;
		int head = small ? 8 : 26;
		int itemH = 24;
		int rh = head + items.length * (itemH + 4) + 8 + 4;
		int rx = 14;
		int ry = Math.max(top, top + (bottom - top - rh) / 2);
		panel(g, rx, ry, rw, rh, false);
		if (!small) eyebrow(g, "USTAWIENIA", rx + 10, ry + 10);
		int y = ry + head;
		for (int i = 0; i < items.length; i++) {
			if (i == items.length - 1) {
				g.fill(rx + 8, y + 2, rx + rw - 8, y + 3, 0x1CFFFFFF);
				y += 8;
			}
			int bx = rx + 4;
			int bw = rw - 8;
			boolean hover = mx >= bx && my >= y && mx < bx + bw && my < y + itemH;
			boolean quit = i == items.length - 1;
			float hv = this.hover.get("rail:" + i, hover);
			if (hv > 0) {
				Theme.box(g, bx, y, bw, itemH, Theme.withAlpha(quit ? 0xE8394D : 0xFFFFFF, Math.round((quit ? 0x33 : 0x26) * hv)));
				int bar = Math.round((itemH - 8) * hv);
				g.fill(bx, y + itemH / 2 - bar / 2, bx + 2, y + itemH / 2 - bar / 2 + bar, quit ? Theme.RED : Theme.GOLD);
			}
			int nudge = Math.round(hv * 2);
			Icons.draw(g, items[i][0], bx + (small ? (bw - 16) / 2 : 6 + nudge), y + 4, 1);
			if (!small) g.text(font, items[i][1], bx + 28 + nudge, y + 8, Anim.mix(Theme.TEXT, quit ? 0xFFFF6170 : 0xFFFFFFFF, hv), false);
			else if (hover) tooltip = Component.literal(items[i][1]);
			hits.add(new Hit(bx, y, bw, itemH, actions[i], items[i][2]));
			y += itemH + 4;
		}
		return rw;
	}

	// ---- play column (centre) ----

	private void playColumn(GuiGraphicsExtractor g, int minX, int top, int bottom, int mx, int my) {
		int cw = Mth.clamp(width * 2 / 5, 210, 270);
		int cx = Math.max(minX, (width - cw) / 2);
		cw = Math.min(cw, width - 14 - cx);
		// Short windows (large GUI scale): smaller buttons and gaps so the panel stays above the status bar.
		boolean compact = bottom - top < 210;
		int bigH = compact ? 40 : 52;
		int gap = compact ? 5 : 6;
		int sep = compact ? 6 : 10;
		int ch = 26 + bigH + gap + bigH + gap + 22 + sep + 26 + (compact ? 8 : 10);
		int cy = Math.max(top, top + (bottom - top - ch) / 2);
		panel(g, cx, cy, cw, ch, true);
		int ix = cx + 10;
		int iw = cw - 20;
		eyebrow(g, "GRAJ", cx + (cw - eyebrowWidth("GRAJ")) / 2, cy + 10);
		int y = cy + 26;

		// Singleplayer: the big orange button.
		float hs = hover.get("sp", mx >= ix && my >= y && mx < ix + iw && my < y + bigH);
		Theme.box(g, ix, y, iw, bigH, Anim.mix(Theme.ORANGE, 0xFFFFB347, hs));
		g.fill(ix + 1, y + 1, ix + iw - 1, y + bigH / 2, Anim.mix(0xFFFFB347, 0xFFFFD27A, hs));
		Theme.frame(g, ix, y, iw, bigH, Anim.mix(0x66FFE8B0, 0xDDFFF1C4, hs));
		shine(g, ix, y, iw, bigH, hs);
		bigButtonContent(g, "world", "JEDNOOSOBOWA", "Twoje światy", ix, y, iw, bigH, INK, 0xB02A1404, 0xFF1A1E36);
		hits.add(new Hit(ix, y, iw, bigH, () -> minecraft.gui.setScreen(new SelectWorldScreen(this)), "singleplayer"));
		y += bigH + gap;

		// Multiplayer: same size, navy.
		boolean mpAllowed = minecraft.allowsMultiplayer();
		boolean hm = mx >= ix && my >= y && mx < ix + iw && my < y + bigH;
		float hmv = hover.get("mp", mpAllowed && hm);
		Theme.box(g, ix, y, iw, bigH, Anim.mix(BTN, BTN_HOVER, hmv));
		Theme.frame(g, ix, y, iw, bigH, Anim.mix(0x40FFB800, Theme.GOLD, hmv));
		bigButtonContent(g, "server", "WIELOOSOBOWA", mpAllowed ? "Serwery i LAN" : "Niedostępne na tym koncie", ix, y, iw, bigH,
			mpAllowed ? 0xFFF4EFE6 : 0xFF6F7593, Theme.MUTED, 0xFF0D1021);
		if (mpAllowed) {
			hits.add(new Hit(ix, y, iw, bigH, () -> {
				Screen s = minecraft.options.skipMultiplayerWarning ? new JoinMultiplayerScreen(this) : new SafetyScreen(this);
				minecraft.gui.setScreen(s);
			}, "multiplayer"));
		} else if (hm) {
			tooltip = Component.translatable("title.multiplayer.disabled");
		}
		y += bigH + gap;

		// Realms: a smaller button.
		float hr = hover.get("realms", mpAllowed && mx >= ix && my >= y && mx < ix + iw && my < y + 22);
		Theme.box(g, ix, y, iw, 22, Anim.mix(0x8C24273E, BTN_HOVER, hr));
		Theme.frame(g, ix, y, iw, 22, Anim.mix(0x1FFFFFFF, 0x80FFB800, hr));
		Icons.draw(g, "clearweather", ix + 5, y + 3, 1);
		g.text(font, "Realms", ix + 26, y + 7, mpAllowed ? Theme.TEXT : 0xFF6F7593, false);
		String rs = "serwery Mojang";
		g.text(font, rs, ix + iw - 6 - font.width(rs), y + 7, Theme.MUTED, false);
		if (mpAllowed) hits.add(new Hit(ix, y, iw, 22, () -> minecraft.gui.setScreen(new RealmsMainScreen(this)), "realms"));
		y += 22 + sep;

		// Torchy Client strip.
		long on = Modules.ALL.stream().filter(Module::enabled).count();
		float ht = hover.get("torchy", mx >= ix && my >= y && mx < ix + iw && my < y + 26);
		Theme.box(g, ix, y, iw, 26, Anim.mix(0x1AFFFFFF, 0x33FFB800, ht));
		Theme.frame(g, ix, y, iw, 26, Anim.mix(0x22FFFFFF, 0x80FFB800, ht));
		Theme.toggle(g, ix + 6, y + 8, true);
		g.text(font, "Torchy Client " + TorchyClient.version(), ix + 31, y + 4, Theme.TEXT, false);
		g.text(font, Theme.fit(font, on + "/" + Modules.ALL.size() + " modułów · Prawy Shift w grze", iw - 37), ix + 31, y + 14, Theme.MUTED, false);
		hits.add(new Hit(ix, y, iw, 26, () -> minecraft.gui.setScreen(new TorchyMenuScreen(this)), "torchy"));
	}

	/** Light streak running over a hovered orange button. */
	private static void shine(GuiGraphicsExtractor g, int x, int y, int w, int h, float hv) {
		if (hv <= 0) return;
		float p = (System.currentTimeMillis() % 1300) / 1300F;
		int sx = x - 14 + Math.round((w + 28) * p);
		int a = Math.round(0x48 * hv);
		for (int i = 0; i < 10; i++) {
			int cx = sx + i - 5;
			if (cx > x && cx < x + w - 1) g.fill(cx, y + 1, cx + 1, y + h - 1, Theme.withAlpha(0xFFFFFF, a - Math.abs(i - 5) * (a / 6)));
		}
	}

	private void bigButtonContent(GuiGraphicsExtractor g, String icon, String title, String sub, int x, int y, int w, int h, int ink, int subInk, int iconBg) {
		int box = Math.min(36, h - 8);
		int by = y + (h - box) / 2;
		Theme.box(g, x + 8, by, box, box, iconBg);
		Icons.draw(g, icon, x + 8 + (box - 32) / 2, by + (box - 32) / 2, 2);
		int tx = x + 16 + box;
		int maxW = w - 22 - box;
		float scale = font.width(title) * 2 <= maxW ? 2 : 1.5F;
		int ty = y + (h - 16 - 4 - 9) / 2;
		g.pose().pushMatrix();
		g.pose().translate(tx, ty);
		g.pose().scale(scale, scale);
		g.text(font, title, 0, 0, ink, false);
		g.pose().popMatrix();
		g.text(font, Theme.fit(font, sub, maxW), tx, ty + 20, subInk, false);
	}

	// ---- status bar ----

	private void statusBar(GuiGraphicsExtractor g, int mx, int my) {
		int y = height - 15;
		String left = "Torchy Client " + TorchyClient.version() + "   •   Minecraft " + SharedConstants.getCurrentVersion().name() + " (Fabric)   •   Konto: " + minecraft.getUser().getName();
		Component credits = Component.translatable("title.credits");
		int cw = font.width(credits);
		int cx = width - cw - 14;
		// Narrow windows: a shorter line so the credits link still fits.
		if (14 + font.width(left) + 10 > cx) left = "Minecraft " + SharedConstants.getCurrentVersion().name() + "  •  " + minecraft.getUser().getName();
		g.text(font, left, 14, y, 0xFFC9C3B6, true);
		if (cx > 14 + font.width(left) + 10) {
			boolean hover = mx >= cx && my >= y - 2 && mx < cx + cw && my < y + 10;
			g.text(font, credits, cx, y, hover ? Theme.GOLD : 0xFF9A98AE, true);
			if (hover) g.fill(cx, y + 9, cx + cw, y + 10, Theme.GOLD);
			hits.add(new Hit(cx, y - 2, cw, 12, () -> minecraft.gui.setScreen(new CreditsAndAttributionScreen(this)), "credits"));
		}
	}

	/** Centre of the clickable element with this label in GUI pixels, or null (used by the in-game test). */
	public int @Nullable [] target(String label) {
		for (Hit h : hits) if (h.label.equals(label)) return new int[] {h.x + h.w / 2, h.y + h.h / 2};
		return null;
	}

	// ---- input ----

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() != InputConstants.MOUSE_BUTTON_LEFT) return false;
		for (int i = hits.size() - 1; i >= 0; i--) {
			Hit hit = hits.get(i);
			if (hit.contains(event.x(), event.y())) {
				hit.action.run();
				return true;
			}
		}
		return false;
	}

	@Override
	public void removed() {
		TorchyConfig.get().save();
	}
}
