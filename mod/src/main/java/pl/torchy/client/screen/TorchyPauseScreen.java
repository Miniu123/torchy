package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.toasts.NowPlayingToast;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.WorldOptionsScreen;
import net.minecraft.client.gui.screens.achievement.StatsScreen;
import net.minecraft.client.gui.screens.advancements.AdvancementsScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.social.SocialInteractionsScreen;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.multiplayer.ClientPacketListener;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.core.Holder;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;
import net.minecraft.server.dialog.Dialog;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;
import pl.torchy.client.TorchyClient;
import pl.torchy.client.hud.Module;
import pl.torchy.client.hud.Modules;
import pl.torchy.client.mixin.PauseScreenInvoker;

/**
 * The pause menu (Esc) in the Torchy style: the game's own entries, plus Torchy Client and the HUD
 * editor, and a card with your session. Still a {@link PauseScreen}, so the game treats it as one.
 */
public final class TorchyPauseScreen extends PauseScreen {
	private record Hit(int x, int y, int w, int h, Runnable action, String label) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	private record Entry(String id, String icon, String label, boolean active, Theme.ButtonStyle style, Runnable action, @Nullable String tip) {
	}

	private final List<Hit> hits = new ArrayList<>();
	private final Anim.Hover hover = new Anim.Hover();
	private long opened;
	/** When "back to game" started the closing animation (0 = not closing). */
	private long closingAt;
	private boolean disconnecting;
	private @Nullable Component tooltip;

	public TorchyPauseScreen() {
		super(true);
	}

	@Override
	protected void init() {
		// Drawn and handled by this screen; no vanilla widgets.
		if (opened == 0) opened = System.currentTimeMillis();
	}

	private static final float CLOSE_MS = 130;

	/** Back to the game: the cards slide away and the background fades, then the menu closes. */
	private void back() {
		if (closingAt != 0) return;
		if (!Anim.enabled()) {
			reallyBack();
			return;
		}
		closingAt = System.currentTimeMillis();
	}

	private void reallyBack() {
		if (minecraft.gui.screen() != this) return;
		minecraft.gui.setScreen(null);
		minecraft.mouseHandler.grabMouse();
	}

	@Override
	public void onClose() {
		// Esc closes with the same animation as the button.
		back();
	}

	/** 1 = fully shown, 0 = gone; follows the opening, then the closing animation. */
	private float shown(float openMs, float delayMs) {
		if (closingAt != 0) {
			float c = Anim.clamp01((System.currentTimeMillis() - closingAt) / CLOSE_MS);
			return 1 - c * c;
		}
		return Anim.easeOut(Anim.progress(opened, openMs, delayMs));
	}

	private void disconnect() {
		if (disconnecting) return;
		disconnecting = true;
		minecraft.getReportingContext().draftReportHandled(minecraft, this, () -> minecraft.disconnectFromWorld(ClientLevel.DEFAULT_QUIT_MESSAGE), true);
	}

	private List<Entry> entries() {
		List<Entry> out = new ArrayList<>();
		boolean inWorld = minecraft.player != null && minecraft.level != null;
		out.add(new Entry("advancements", "combo", "Osiągnięcia", inWorld, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new AdvancementsScreen(minecraft.player.connection.getAdvancements(), this)), null));
		out.add(new Entry("stats", "info", "Statystyki", inWorld, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new StatsScreen(this, minecraft.player.getStats())), null));
		out.add(new Entry("options", "gear", "Opcje", true, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new OptionsScreen(this, minecraft.options)), null));
		out.add(new Entry("world", "world", "Opcje świata", minecraft.level != null, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new WorldOptionsScreen(this, minecraft.level)), "Trudność, zasady gry i otwarcie świata w sieci LAN."));
		out.add(new Entry("torchy", "theme", "Torchy Client", true, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new TorchyMenuScreen(this)), "Mody i ustawienia Torchy Client (w grze także Prawy Shift)."));
		out.add(new Entry("editor", "keystrokes", "Edytor HUD", true, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new HudEditorScreen(this)), "Przesuwaj, powiększaj i ukrywaj elementy HUD."));
		out.add(new Entry("social", "globe", "Gracze", inWorld, Theme.ButtonStyle.NORMAL,
			() -> minecraft.gui.setScreen(new SocialInteractionsScreen(this)), "Wyciszanie i zgłaszanie graczy."));
		Optional<? extends Holder<Dialog>> extra = inWorld ? ((PauseScreenInvoker) (Object) this).torchy$customAdditions() : Optional.empty();
		if (extra.isPresent()) {
			Holder<Dialog> dialog = extra.get();
			out.add(new Entry("server", "server", Theme.fit(font, dialog.value().common().computeExternalTitle().getString(), 80), true,
				Theme.ButtonStyle.NORMAL, () -> minecraft.player.connection.showDialog(dialog, this), "Dodatkowe opcje od serwera."));
		}
		return out;
	}

	// ---- drawing ----

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		if (minecraft.gui.screen() == this) extractBlurredBackground(g);
		float e = shown(220, 0);
		g.fill(0, 0, width, height, Theme.withAlpha(0x060812, Math.round(0x8C * e)));
		g.fillGradient(0, height / 2, width, height, 0x00060812, Theme.withAlpha(0x060812, Math.round(0x90 * e)));
		minecraft.gui.hud.extractDeferredSubtitles();
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		hits.clear();
		tooltip = null;
		hover.frame();
		if (closingAt != 0 && System.currentTimeMillis() - closingAt >= CLOSE_MS) {
			minecraft.execute(this::reallyBack);
		}
		boolean wide = width >= 470;
		int cw = Math.min(230, width - 20);
		int infoW = 170;
		int total = wide ? cw + 10 + infoW : cw;
		int x = (width - total) / 2;
		List<Entry> entries = entries();
		int rows = (entries.size() + 1) / 2;
		int ch = 38 + 26 + 6 + rows * 24 + 10 + 22 + 10;
		int y = Math.max(6, (height - ch) / 2);

		mainCard(g, entries, x, y, cw, ch, mouseX, mouseY);
		if (wide) sessionCard(g, x + cw + 10, y, infoW, ch);
		if (rendersNowPlayingToast()) NowPlayingToast.extractToast(g, font);
		if (tooltip != null) g.setTooltipForNextFrame(font, font.split(tooltip, 200), mouseX, mouseY);
	}

	private void mainCard(GuiGraphicsExtractor g, List<Entry> entries, int x, int y, int w, int h, int mx, int my) {
		float e = shown(300, 0);
		g.pose().pushMatrix();
		g.pose().translate(-(1 - e) * 24, 0);
		if (closingAt != 0) {
			// Shrinks a little while leaving.
			float s = 0.75F + 0.25F * e;
			g.pose().translate(x + w / 2F, y + h / 2F);
			g.pose().scale(s, s);
			g.pose().translate(-(x + w / 2F), -(y + h / 2F));
		}
		Theme.box(g, x, y, w, h, 0xF213182E);
		Theme.frame(g, x, y, w, h, 0x40FFB800);
		Theme.topEdge(g, x, y, w);

		Theme.torch(g, x + 10, y + 7, 1);
		g.pose().pushMatrix();
		g.pose().translate(x + 26, y + 9);
		g.pose().scale(2, 2);
		g.text(font, "PAUZA", 0, 0, 0xFFF4EFE6, true);
		g.pose().popMatrix();
		int tx = x + 26 + font.width("PAUZA") * 2 + 6;
		g.text(font, minecraft.isLocalServer() ? "JEDNOOSOBOWA" : "WIELOOSOBOWA", tx, y + 10, Theme.GOLD, false);
		g.text(font, Theme.fit(font, place(), x + w - 8 - tx), tx, y + 20, Theme.MUTED, false);
		g.fill(x + 1, y + 34, x + w - 1, y + 35, 0x14FFFFFF);

		int ix = x + 8;
		int iw = w - 16;
		int cy = y + 40;
		// Back to game: the big orange button.
		boolean overBack = mx >= ix && my >= cy && mx < ix + iw && my < cy + 24;
		Theme.button(g, font, "Wróć do gry", ix, cy, iw, 24, Theme.ButtonStyle.PRIMARY, true, hover.get("back", overBack));
		hits.add(new Hit(ix, cy, iw, 24, this::back, "back"));
		cy += 30;

		int half = (iw - 4) / 2;
		for (int i = 0; i < entries.size(); i++) {
			Entry en = entries.get(i);
			int col = i % 2;
			int bx = ix + col * (half + 4);
			int by = cy + (i / 2) * 24;
			int bw = i == entries.size() - 1 && col == 0 ? iw : half;
			// Tiles drop in one after another.
			float te = Anim.easeOut(Anim.progress(opened, 240, 60 + i * 30F));
			int dy = Math.round((1 - te) * 8);
			tile(g, en, bx, by - dy, bw, 20, mx, my);
		}
		cy += ((entries.size() + 1) / 2) * 24 + 4;
		g.fill(ix, cy, ix + iw, cy + 1, 0x14FFFFFF);
		cy += 6;
		String quit = CommonComponents.disconnectButtonLabel(minecraft.isLocalServer()).getString();
		tile(g, new Entry("disconnect", "quit", quit, !disconnecting, Theme.ButtonStyle.DANGER, this::disconnect,
			minecraft.isLocalServer() ? "Zapisuje świat i wraca do menu." : "Wychodzi z serwera."), ix, cy, iw, 22, mx, my);
		if (minecraft.getReportingContext().hasDraftReport()) Theme.chip(g, font, "szkic zgłoszenia", ix + iw - 90, cy + 5);
		Anim.fadeCover(g, opened, x, y, w, h, 0x13182E, 0);
		g.pose().popMatrix();
	}

	private void tile(GuiGraphicsExtractor g, Entry en, int x, int y, int w, int h, int mx, int my) {
		boolean over = en.active && mx >= x && my >= y && mx < x + w && my < y + h;
		float hv = hover.get("tile:" + en.id, over);
		boolean danger = en.style == Theme.ButtonStyle.DANGER;
		if (!en.active) {
			Theme.box(g, x, y, w, h, 0x14FFFFFF);
		} else {
			Theme.box(g, x, y, w, h, Anim.mix(0xD924273E, danger ? 0xF24A1E2C : 0xF2343754, hv));
			Theme.frame(g, x, y, w, h, Anim.mix(0x1FFFFFFF, danger ? 0xAAE8394D : 0x99FFB800, hv));
			int bar = Math.round((h - 6) * hv);
			if (bar > 0) g.fill(x + 1, y + h / 2 - bar / 2, x + 3, y + h / 2 - bar / 2 + bar, danger ? Theme.RED : Theme.GOLD);
		}
		// The icon nudges right on hover.
		int ix = x + 4 + Math.round(hv * 2);
		Icons.draw(g, en.icon, ix, y + (h - 16) / 2, 1);
		int color = !en.active ? 0xFF5F6483 : Anim.mix(Theme.TEXT, danger ? 0xFFFF8A96 : 0xFFFFFFFF, hv);
		g.text(font, Theme.fit(font, en.label, w - 28), ix + 20, y + (h - 8) / 2, color, false);
		if (en.id.equals("torchy")) {
			long on = Modules.ALL.stream().filter(Module::enabled).count();
			String n = String.valueOf(on);
			if (font.width(en.label) + 28 + font.width(n) + 10 < w) {
				Theme.box(g, x + w - font.width(n) - 10, y + 5, font.width(n) + 6, 10, 0x33FFB800);
				g.text(font, n, x + w - font.width(n) - 7, y + 6, Theme.GOLD, false);
			}
		}
		if (en.active) hits.add(new Hit(x, y, w, h, en.action, en.id));
		if (over && en.tip != null) tooltip = Component.literal(en.tip);
	}

	private String place() {
		if (minecraft.isLocalServer() && minecraft.getSingleplayerServer() != null) {
			return minecraft.getSingleplayerServer().getWorldData().getLevelName();
		}
		ServerData server = minecraft.getCurrentServer();
		return server != null ? server.name : "Serwer";
	}

	private void sessionCard(GuiGraphicsExtractor g, int x, int y, int w, int h) {
		float e = shown(300, 90);
		g.pose().pushMatrix();
		g.pose().translate((1 - e) * 24, 0);
		if (closingAt != 0) {
			float s = 0.75F + 0.25F * e;
			g.pose().translate(x + w / 2F, y + h / 2F);
			g.pose().scale(s, s);
			g.pose().translate(-(x + w / 2F), -(y + h / 2F));
		}
		Theme.box(g, x, y, w, h, 0xE60D0F1D);
		Theme.frame(g, x, y, w, h, 0x1CFFC480);
		int cy = y + 10;
		g.text(font, "TWOJA SESJA", x + 10, cy, 0xFFC9C3B6, false);
		cy += 16;
		long ms = System.currentTimeMillis() - TorchyClient.worldJoinedAt();
		long min = ms / 60000;
		String time = min >= 60 ? (min / 60) + " h " + (min % 60) + " min" : min + " min";
		cy = stat(g, "session", "Czas w świecie", time, x, cy, w);
		ClientPacketListener conn = minecraft.getConnection();
		if (!minecraft.isLocalServer() && conn != null) {
			cy = stat(g, "server", "Gracze online", String.valueOf(conn.getOnlinePlayers().size()), x, cy, w);
			PlayerInfo me = minecraft.player != null ? conn.getPlayerInfo(minecraft.player.getUUID()) : null;
			if (me != null) cy = stat(g, "ping", "Twój ping", me.getLatency() + " ms", x, cy, w);
		} else if (minecraft.level != null) {
			long day = minecraft.level.getOverworldClockTime() / 24000L + 1;
			cy = stat(g, "daytime", "Dzień w świecie", String.valueOf(day), x, cy, w);
		}
		long on = Modules.ALL.stream().filter(Module::enabled).count();
		cy = stat(g, "theme", "Moduły Torchy", on + "/" + Modules.ALL.size(), x, cy, w);
		cy = stat(g, "fps", "FPS", String.valueOf(minecraft.getFps()), x, cy, w);

		// Breathing torch at the bottom.
		int ty = y + h - 40;
		double t = System.currentTimeMillis() / 1000.0;
		double pulse = Math.sin(t * 2.4) * 0.5 + 0.5;
		for (int r = 3; r >= 1; r--) {
			int rad = r * 6 + (int) Math.round(pulse * 2);
			Theme.box(g, x + w / 2 - rad, ty + 6 - rad, rad * 2, rad * 2, Theme.withAlpha(0xFF9A3C, 8 + (3 - r) * 6));
		}
		Theme.torch(g, x + w / 2 - 6, ty - 4, 1);
		g.centeredText(font, "Prawy Shift: mody Torchy", x + w / 2, y + h - 12, 0xFF6F7593);
		g.pose().popMatrix();
	}

	private int stat(GuiGraphicsExtractor g, String icon, String label, String value, int x, int y, int w) {
		Icons.draw(g, icon, x + 8, y, 1);
		g.text(font, label, x + 28, y + 1, Theme.MUTED, false);
		g.text(font, value, x + 28, y + 10, 0xFFFFFFFF, false);
		return y + 24;
	}

	// ---- input ----

	@Override
	public boolean keyPressed(net.minecraft.client.input.KeyEvent event) {
		if (closingAt != 0) return true;
		return super.keyPressed(event);
	}

	/** For the in-game test: centre of the element with this label, or null. */
	public int @Nullable [] target(String label) {
		for (Hit hit : hits) if (hit.label.equals(label)) return new int[] {hit.x + hit.w / 2, hit.y + hit.h / 2};
		return null;
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() != InputConstants.MOUSE_BUTTON_LEFT || closingAt != 0) return closingAt != 0;
		for (int i = hits.size() - 1; i >= 0; i--) {
			Hit hit = hits.get(i);
			if (hit.contains(event.x(), event.y())) {
				hit.action.run();
				return true;
			}
		}
		return false;
	}
}
