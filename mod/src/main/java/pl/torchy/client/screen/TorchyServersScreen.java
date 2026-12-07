package pl.torchy.client.screen;

import com.google.common.util.concurrent.ThreadFactoryBuilder;
import com.mojang.blaze3d.platform.InputConstants;
import com.mojang.blaze3d.platform.NativeImage;
import it.unimi.dsi.fastutil.booleans.BooleanConsumer;
import java.net.UnknownHostException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import net.minecraft.SharedConstants;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.ConfirmScreen;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.DirectJoinServerScreen;
import net.minecraft.client.gui.screens.FaviconTexture;
import net.minecraft.client.gui.screens.ManageServerScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.ServerList;
import net.minecraft.client.multiplayer.ServerStatusPinger;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.network.chat.CommonComponents;
import net.minecraft.network.chat.Component;
import net.minecraft.server.network.EventLoopGroupHolder;
import net.minecraft.util.FormattedCharSequence;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;

/**
 * Multiplayer in the Torchy style: "Twoje serwery" (the normal server list, saved in servers.dat)
 * and "Polecane" (a few big public servers). Adding, editing, deleting and direct connect use the
 * game's own screens, so nothing about the saved list changes compared to vanilla.
 */
public final class TorchyServersScreen extends Screen {
	private static final int HEADER_H = 32;
	private static final int FOOTER_H = 26;
	private static final int ROW_H = 40;
	static final ExecutorService PINGER_POOL = Executors.newFixedThreadPool(4,
		new ThreadFactoryBuilder().setNameFormat("Torchy Server Pinger #%d").setDaemon(true).build());

	/** Recommended servers: big, long-running public networks with an official address. */
	private record Recommended(String name, String ip, String tag, String about) {
	}

	private static final List<Recommended> RECOMMENDED = List.of(
		new Recommended("Hypixel", "mc.hypixel.net", "Minigry", "Największa sieć minigier: SkyBlock, BedWars, SkyWars i dużo więcej."),
		new Recommended("CubeCraft", "play.cubecraft.net", "Minigry", "EggWars, SkyWars, Parkour i tryby drużynowe."),
		new Recommended("Wynncraft", "play.wynncraft.com", "RPG", "Duży serwer RPG z zadaniami, klasami i własnym światem."),
		new Recommended("Minemen Club", "eu.minemen.club", "PvP", "Serwer PvP: rankingowe walki 1v1, duele i treningi."));

	/** Lets "Klasyczna lista" open the vanilla screen once without it being replaced by this one. */
	public static boolean openVanillaOnce;

	private enum Tab { MINE, RECOMMENDED }

	private record Hit(int x, int y, int w, int h, Runnable action, String label) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	private final Screen parent;
	private final ServerStatusPinger pinger = new ServerStatusPinger();
	private final List<Hit> hits = new ArrayList<>();
	private final Map<ServerData, FaviconTexture> icons = new HashMap<>();
	private final Map<ServerData, byte[]> iconBytes = new HashMap<>();
	private @Nullable ServerList servers;
	private final List<ServerData> recommended = new ArrayList<>();
	private Tab tab = Tab.MINE;
	private @Nullable ServerData selected;
	private @Nullable ServerData editing;
	private double scroll;
	private @Nullable Component tooltip;
	private final Anim.Hover hover = new Anim.Hover();
	private long opened;
	/** When the list content last changed (tab switch), for the rows sliding in one after another. */
	private long listShown;

	// Layout, set every frame.
	private int x0;
	private int y0;
	private int w;
	private int h;
	private int listTop;
	private int listBottom;

	public TorchyServersScreen(Screen parent) {
		super(Component.translatable("multiplayer.title"));
		this.parent = parent;
		for (Recommended r : RECOMMENDED) recommended.add(new ServerData(r.name, r.ip, ServerData.Type.OTHER));
	}

	@Override
	protected void init() {
		if (opened == 0) opened = listShown = System.currentTimeMillis();
		if (servers == null) {
			servers = new ServerList(minecraft);
			servers.load();
			// No saved servers yet: start on the recommendations instead of an empty list.
			if (servers.size() == 0) tab = Tab.RECOMMENDED;
		}
		// Pings cut off when another screen was open (add/edit/connect) start again.
		for (ServerData d : shown()) if (d.state() == ServerData.State.PINGING) d.setState(ServerData.State.INITIAL);
	}

	@Override
	public void tick() {
		pinger.tick();
	}

	@Override
	public void removed() {
		pinger.removeAll();
	}

	@Override
	public void onClose() {
		for (FaviconTexture t : icons.values()) t.close();
		icons.clear();
		iconBytes.clear();
		minecraft.gui.setScreen(parent);
	}

	private List<ServerData> mine() {
		List<ServerData> out = new ArrayList<>();
		if (servers != null) for (int i = 0; i < servers.size(); i++) out.add(servers.get(i));
		return out;
	}

	private List<ServerData> shown() {
		return tab == Tab.MINE ? mine() : recommended;
	}

	private @Nullable Recommended info(ServerData d) {
		int i = recommended.indexOf(d);
		return i >= 0 ? RECOMMENDED.get(i) : null;
	}

	// ---- drawing ----

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		TorchyTitleScreen.drawScene(g, width, height);
		g.fill(0, 0, width, height, 0x55060712);
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		hits.clear();
		tooltip = null;
		hover.frame();
		w = Math.min(width - 12, 560);
		h = Math.min(height - 12, 360);
		x0 = (width - w) / 2;
		y0 = (height - h) / 2;
		listTop = y0 + HEADER_H + 22;
		listBottom = y0 + h - FOOTER_H - 4;

		Anim.beginOpen(g, opened, x0 + w / 2, y0 + h / 2, 0);
		Theme.box(g, x0, y0, w, h, 0xF213182E);
		Theme.frame(g, x0, y0, w, h, 0x40FFB800);
		Theme.topEdge(g, x0, y0, w);

		header(g, mouseX, mouseY);
		tabs(g, mouseX, mouseY);
		list(g, mouseX, mouseY);
		footer(g, mouseX, mouseY);
		Anim.fadeCover(g, opened, x0, y0, w, h, 0x13182E, 0);
		Anim.endOpen(g);
		if (tooltip != null) g.setTooltipForNextFrame(font, font.split(tooltip, 200), mouseX, mouseY);
	}

	private void header(GuiGraphicsExtractor g, int mx, int my) {
		Theme.torch(g, x0 + 10, y0 + 5, 1);
		g.pose().pushMatrix();
		g.pose().translate(x0 + 26, y0 + 8);
		g.pose().scale(2, 2);
		g.text(font, "SERWERY", 0, 0, 0xFFF4EFE6, true);
		g.pose().popMatrix();
		int tx = x0 + 26 + font.width("SERWERY") * 2 + 6;
		g.text(font, "WIELOOSOBOWA", tx, y0 + 9, Theme.GOLD, false);
		g.text(font, "Minecraft " + SharedConstants.getCurrentVersion().name(), tx, y0 + 19, Theme.MUTED, false);

		int bx = x0 + w - 22;
		float hoverX = hover.get("close", mx >= bx && my >= y0 + 8 && mx < bx + 14 && my < y0 + 22);
		Theme.box(g, bx, y0 + 8, 14, 14, Anim.mix(0x14FFFFFF, 0x55E8394D, hoverX));
		Theme.frame(g, bx, y0 + 8, 14, 14, Anim.mix(0x40FFFFFF, 0xAAE8394D, hoverX));
		g.centeredText(font, "×", bx + 7, y0 + 11, Theme.TEXT);
		hits.add(new Hit(bx, y0 + 8, 14, 14, this::onClose, "close"));

		// Vanilla list for LAN worlds and anything this screen does not show.
		String classic = "Klasyczna lista";
		int cw = font.width(classic) + 10;
		int cx = bx - 6 - cw;
		boolean hoverC = mx >= cx && my >= y0 + 8 && mx < cx + cw && my < y0 + 22;
		float hc = hover.get("classic", hoverC);
		Theme.box(g, cx, y0 + 8, cw, 14, Anim.mix(0x14FFFFFF, 0x30FFFFFF, hc));
		Theme.frame(g, cx, y0 + 8, cw, 14, Anim.mix(0x24FFFFFF, 0x80FFB800, hc));
		g.text(font, classic, cx + 5, y0 + 11, Anim.mix(Theme.MUTED, Theme.TEXT, hc), false);
		hits.add(new Hit(cx, y0 + 8, cw, 14, () -> {
			openVanillaOnce = true;
			minecraft.gui.setScreen(new JoinMultiplayerScreen(parent));
		}, "classic"));
		if (hoverC) tooltip = Component.literal("Zwykła lista serwerów z gry, razem z grami w sieci lokalnej (LAN).");
		g.fill(x0 + 1, y0 + HEADER_H, x0 + w - 1, y0 + HEADER_H + 1, 0x14FFFFFF);
	}

	private void tabs(GuiGraphicsExtractor g, int mx, int my) {
		int y = y0 + HEADER_H + 5;
		int x = x0 + 8;
		String mineCount = String.valueOf(servers == null ? 0 : servers.size());
		String recCount = String.valueOf(recommended.size());
		int w1 = font.width("Twoje serwery") + font.width(mineCount) + 18;
		int w2 = font.width("Polecane") + font.width(recCount) + 18;
		// The orange pill slides between the tabs.
		float px = hover.follow("tabx", tab == Tab.MINE ? x : x + w1 + 4);
		float pw = hover.follow("tabw", tab == Tab.MINE ? w1 : w2);
		Theme.box(g, Math.round(px), y, Math.round(pw), 15, Theme.ORANGE);
		g.fill(Math.round(px) + 1, y + 1, Math.round(px + pw) - 1, y + 7, Theme.GOLD);
		x = tab(g, "Twoje serwery", mineCount, Tab.MINE, x, y, mx, my, px, pw);
		tab(g, "Polecane", recCount, Tab.RECOMMENDED, x + 4, y, mx, my, px, pw);
		String hint = tab == Tab.MINE ? "Twoja lista z gry (servers.dat)" : "Duże serwery publiczne";
		g.text(font, hint, x0 + w - 8 - font.width(hint), y + 4, 0xFF6F7593, false);
	}

	private int tab(GuiGraphicsExtractor g, String label, String count, Tab t, int x, int y, int mx, int my, float px, float pw) {
		int tw = font.width(label) + font.width(count) + 18;
		// Dark text where the sliding pill covers the tab.
		boolean on = Math.abs(px - x) < tw / 2F && Math.abs(pw - tw) < tw / 2F;
		float hv = hover.get("tab:" + t, tab != t && mx >= x && my >= y && mx < x + tw && my < y + 15);
		if (!on) {
			Theme.box(g, x, y, tw, 15, Anim.mix(0x12FFFFFF, 0x2EFFFFFF, hv));
			Theme.frame(g, x, y, tw, 15, Anim.mix(0x1CFFFFFF, 0x66FFB800, hv));
		}
		g.text(font, label, x + 6, y + 4, on ? 0xFF2A1404 : Theme.TEXT, false);
		g.text(font, count, x + tw - 6 - font.width(count), y + 4, on ? 0xB02A1404 : Theme.MUTED, false);
		hits.add(new Hit(x, y, tw, 15, () -> {
			if (tab != t) {
				tab = t;
				scroll = 0;
				selected = null;
				listShown = System.currentTimeMillis();
				hover.set("scroll", 0);
			}
		}, t == Tab.MINE ? "tab:mine" : "tab:recommended"));
		return x + tw;
	}

	private void list(GuiGraphicsExtractor g, int mx, int my) {
		List<ServerData> list = shown();
		int lx = x0 + 8;
		int lw = w - 16;
		int content = list.size() * (ROW_H + 3);
		int view = listBottom - listTop;
		scroll = Math.max(0, Math.min(scroll, Math.max(0, content - view)));
		if (list.isEmpty()) {
			int cy = (listTop + listBottom) / 2 - 16;
			Icons.draw(g, "server", x0 + w / 2 - 16, cy - 30, 2);
			g.centeredText(font, "Nie masz jeszcze zapisanych serwerów", x0 + w / 2, cy + 8, Theme.TEXT);
			g.centeredText(font, "Dodaj własny przyciskiem na dole albo wybierz coś z Polecanych.", x0 + w / 2, cy + 20, Theme.MUTED);
			return;
		}
		int rowW = content > view ? lw - 6 : lw;
		// Smooth scrolling: rows glide after the wheel's target.
		float shown = hover.follow("scroll", (float) scroll, 0.99999);
		g.enableScissor(lx, listTop, lx + lw, listBottom);
		for (int i = 0; i < list.size(); i++) {
			int ry = listTop + i * (ROW_H + 3) - Math.round(shown);
			if (ry + ROW_H < listTop || ry > listBottom) continue;
			// Rows slide in from the right one after another.
			float e = Anim.easeOut(Anim.progress(listShown, 260, i * 45F));
			int off = Math.round((1 - e) * 24);
			row(g, list.get(i), i, lx + off, ry, rowW, mx, my);
		}
		g.disableScissor();
		if (content > view) {
			int barH = Math.max(14, view * view / content);
			int barY = listTop + (int) ((view - barH) * (Math.min(shown, content - view) / (content - view)));
			g.fill(lx + lw - 3, listTop, lx + lw - 1, listBottom, 0x14FFFFFF);
			g.fill(lx + lw - 3, barY, lx + lw - 1, barY + barH, 0x99FFB800);
		}
	}

	private void row(GuiGraphicsExtractor g, ServerData d, int index, int x, int y, int rw, int mx, int my) {
		ping(d);
		boolean sel = d == selected;
		boolean hover = mx >= x && mx < x + rw && my >= Math.max(y, listTop) && my < Math.min(y + ROW_H, listBottom);
		float hv = this.hover.get("row:" + d.ip + index, hover);
		float sv = this.hover.get("sel:" + d.ip + index, sel);
		Theme.box(g, x, y, rw, ROW_H, Anim.mix(Anim.mix(0x10FFFFFF, 0x1CFFFFFF, hv), 0x26FF8A00, sv));
		Theme.frame(g, x, y, rw, ROW_H, Anim.mix(Anim.mix(0x14FFFFFF, 0x40FFFFFF, hv), Theme.GOLD, sv));
		int accent = Math.round((ROW_H - 10) * sv);
		if (accent > 0) g.fill(x, y + ROW_H / 2 - accent / 2, x + 2, y + ROW_H / 2 - accent / 2 + accent, Theme.GOLD);
		int top = Math.max(y, listTop);
		int bottom = Math.min(y + ROW_H, listBottom);
		if (bottom > top) {
			hits.add(new Hit(x, top, rw, bottom - top, () -> {
				if (selected == d && System.currentTimeMillis() - lastClick < 350) join(d);
				selected = d;
				lastClick = System.currentTimeMillis();
			}, "row:" + index));
		}

		// Server icon (or the default one) in a framed square.
		Theme.box(g, x + 4, y + 4, 32, 32, 0xB0050610);
		g.blit(RenderPipelines.GUI_TEXTURED, icon(d).textureLocation(), x + 4, y + 4, 0, 0, 32, 32, 32, 32);
		Theme.frame(g, x + 3, y + 3, 34, 34, sel ? Theme.GOLD : 0x40FFB800);

		// Right side: ping bars and players, or a join button on hover.
		int right = x + rw - 6;
		int barsX = right - 13;
		pingBars(g, d, barsX, y + 6, mx, my);
		Component status = d.state() == ServerData.State.INCOMPATIBLE ? Component.literal(d.version.getString()) : d.status;
		int sw = font.width(status);
		int statusColor = d.state() == ServerData.State.INCOMPATIBLE ? Theme.RED : Theme.MUTED;
		g.text(font, status, barsX - 6 - sw, y + 6, statusColor, false);
		if (d.state() == ServerData.State.SUCCESSFUL && mx >= barsX - 6 - sw && mx < barsX - 6 && my >= y + 4 && my < y + 15 && !d.playerList.isEmpty()) {
			tooltip = Component.literal(String.join("\n", d.playerList.stream().map(Component::getString).toList()));
		}

		int tx = x + 42;
		int textMax = barsX - 12 - sw - tx;
		Recommended r = info(d);
		g.text(font, Theme.fit(font, d.name, textMax), tx, y + 6, 0xFFFFFFFF, false);
		if (r != null) {
			int cx = tx + Math.min(textMax, font.width(d.name)) + 5;
			if (cx + font.width(r.tag) + 6 < barsX - 12 - sw) Theme.chip(g, font, r.tag, cx, y + 4);
		}
		int lineMax = (hv > 0.05F ? right - 58 : right) - tx;
		if (r != null) {
			g.text(font, Theme.fit(font, r.about, lineMax), tx, y + 18, Theme.TEXT, false);
			List<FormattedCharSequence> motd = font.split(d.motd, lineMax);
			if (!motd.isEmpty()) g.text(font, motd.get(0), tx, y + 28, Theme.MUTED, false);
			else g.text(font, d.ip, tx, y + 28, 0xFF6F7593, false);
		} else {
			List<FormattedCharSequence> motd = font.split(d.motd, lineMax);
			for (int i = 0; i < Math.min(2, motd.size()); i++) g.text(font, motd.get(i), tx, y + 18 + i * 10, Theme.MUTED, false);
			if (motd.isEmpty()) g.text(font, d.ip, tx, y + 18, 0xFF6F7593, false);
		}

		if (hv > 0.05F && bottom > top) {
			int jw = 48;
			int jx = right - jw + Math.round((1 - hv) * 10);
			int jy = y + ROW_H - 18;
			boolean hj = hover && mx >= jx && my >= jy && mx < jx + jw && my < jy + 14;
			Theme.button(g, font, "Dołącz", jx, jy, jw, 14, Theme.ButtonStyle.PRIMARY, true, this.hover.get("join:" + index, hj));
			if (hover && jy >= listTop && jy + 14 <= listBottom) hits.add(new Hit(jx, jy, jw, 14, () -> join(d), "join:" + index));
		}
	}

	private long lastClick;

	/** Five bars in the theme colours instead of the vanilla signal sprite. */
	private void pingBars(GuiGraphicsExtractor g, ServerData d, int x, int y, int mx, int my) {
		Component tip = drawPingBars(g, d, x, y, mx, my);
		if (tip != null) tooltip = tip;
	}

	/** Draws the ping bars; returns the tooltip when the mouse is over them. */
	static @Nullable Component drawPingBars(GuiGraphicsExtractor g, ServerData d, int x, int y, int mx, int my) {
		int lit;
		int color;
		Component tip;
		switch (d.state()) {
			case SUCCESSFUL -> {
				lit = d.ping < 150 ? 5 : d.ping < 300 ? 4 : d.ping < 600 ? 3 : d.ping < 1000 ? 2 : 1;
				color = lit >= 4 ? Theme.GREEN : lit >= 3 ? Theme.GOLD : Theme.RED;
				tip = Component.literal("Ping: " + d.ping + " ms");
			}
			case INCOMPATIBLE -> {
				lit = 0;
				color = Theme.RED;
				tip = Component.literal("Inna wersja gry: " + d.version.getString());
			}
			case UNREACHABLE -> {
				lit = 0;
				color = Theme.RED;
				tip = Component.translatable("multiplayer.status.no_connection");
			}
			default -> {
				// Pinging: a bar runs back and forth.
				int t = (int) (System.currentTimeMillis() / 120 % 8);
				lit = -(t > 4 ? 8 - t : t) - 1;
				color = Theme.GOLD;
				tip = Component.translatable("multiplayer.status.pinging");
			}
		}
		for (int i = 0; i < 5; i++) {
			int bh = 2 + i * 2;
			int bx = x + i * 3;
			boolean on = lit > 0 ? i < lit : lit < 0 && i == -lit - 1;
			int c = on ? color : (d.state() == ServerData.State.UNREACHABLE || d.state() == ServerData.State.INCOMPATIBLE) ? 0x66E8394D : 0x30FFFFFF;
			g.fill(bx, y + 10 - bh, bx + 2, y + 10, c);
		}
		return mx >= x - 1 && mx < x + 15 && my >= y && my < y + 11 ? tip : null;
	}

	private void footer(GuiGraphicsExtractor g, int mx, int my) {
		int y = y0 + h - FOOTER_H + 4;
		g.fill(x0 + 1, y - 5, x0 + w - 1, y - 4, 0x14FFFFFF);
		int x = x0 + 8;
		boolean has = selected != null;
		x = button(g, "Dołącz", x, y, mx, my, has, true, () -> join(selected), "join");
		if (tab == Tab.MINE) {
			x = button(g, "Dodaj serwer", x, y, mx, my, true, false, this::addServer, "add");
			x = button(g, "Bezpośrednio", x, y, mx, my, true, false, this::directJoin, "direct");
			x = button(g, "Edytuj", x, y, mx, my, has, false, this::editServer, "edit");
			x = button(g, "Usuń", x, y, mx, my, has, false, this::deleteServer, "delete");
		} else {
			boolean saved = has && servers != null && servers.get(selected.ip) != null;
			x = button(g, saved ? "Już na liście" : "Dodaj do moich", x, y, mx, my, has && !saved, false, this::saveRecommended, "save");
		}
		button(g, "Odśwież", x, y, mx, my, true, false, this::refresh, "refresh");
		int bw = font.width("Wróć") + 16;
		button(g, "Wróć", x0 + w - 8 - bw, y, mx, my, true, false, this::onClose, "back");
	}

	private int button(GuiGraphicsExtractor g, String label, int x, int y, int mx, int my, boolean active, boolean primary, Runnable action, String id) {
		int bw = font.width(label) + 16;
		boolean over = active && mx >= x && my >= y && mx < x + bw && my < y + 16;
		Theme.ButtonStyle style = primary ? Theme.ButtonStyle.PRIMARY : id.equals("delete") ? Theme.ButtonStyle.DANGER : Theme.ButtonStyle.NORMAL;
		Theme.button(g, font, label, x, y, bw, 16, style, active, hover.get("btn:" + id, over));
		if (active) hits.add(new Hit(x, y, bw, 16, action, id));
		return x + bw + 4;
	}

	// ---- pinging and icons ----

	private void ping(ServerData d) {
		boolean saved = tab == Tab.MINE;
		startPing(minecraft, pinger, d, () -> {
			if (saved && servers != null) servers.save();
		});
	}

	/** Pings {@code d} on the Torchy pinger threads if it was not pinged yet; {@code onSave} runs on the game thread. */
	static void startPing(net.minecraft.client.Minecraft minecraft, ServerStatusPinger pinger, ServerData d, Runnable onSave) {
		if (d.state() != ServerData.State.INITIAL) return;
		d.setState(ServerData.State.PINGING);
		d.motd = CommonComponents.EMPTY;
		d.status = CommonComponents.EMPTY;
		PINGER_POOL.submit(() -> {
			try {
				pinger.pingServer(d, () -> minecraft.execute(onSave), () -> d.setState(d.protocol == SharedConstants.getCurrentVersion().protocolVersion()
					? ServerData.State.SUCCESSFUL : ServerData.State.INCOMPATIBLE),
					EventLoopGroupHolder.remote(minecraft.options.useNativeTransport()));
			} catch (UnknownHostException e) {
				d.setState(ServerData.State.UNREACHABLE);
				d.motd = Component.translatable("multiplayer.status.cannot_resolve").withColor(0xE8394D);
			} catch (Exception e) {
				d.setState(ServerData.State.UNREACHABLE);
				d.motd = Component.translatable("multiplayer.status.cannot_connect").withColor(0xE8394D);
			}
		});
	}

	private FaviconTexture icon(ServerData d) {
		return updateIcon(minecraft, icons, iconBytes, d);
	}

	/** Server icon texture for {@code d}, re-uploaded when the ping brought a new favicon. */
	static FaviconTexture updateIcon(net.minecraft.client.Minecraft minecraft, Map<ServerData, FaviconTexture> icons, Map<ServerData, byte[]> iconBytes, ServerData d) {
		FaviconTexture t = icons.computeIfAbsent(d, s -> FaviconTexture.forServer(minecraft.getTextureManager(), s.ip));
		byte[] bytes = d.getIconBytes();
		if (!Arrays.equals(bytes, iconBytes.get(d))) {
			iconBytes.put(d, bytes);
			if (bytes == null) {
				t.clear();
			} else {
				try {
					t.upload(NativeImage.read(bytes));
				} catch (Throwable e) {
					d.setIconBytes(null);
					t.clear();
				}
			}
		}
		return t;
	}

	// ---- actions ----

	private void join(@Nullable ServerData d) {
		if (d == null) return;
		ConnectScreen.startConnecting(this, minecraft, ServerAddress.parseString(d.ip), d, false, null);
	}

	private void refresh() {
		pinger.removeAll();
		for (ServerData d : shown()) d.setState(ServerData.State.INITIAL);
	}

	private void addServer() {
		editing = new ServerData("", "", ServerData.Type.OTHER);
		BooleanConsumer done = ok -> {
			if (ok && servers != null && editing != null) {
				ServerData hidden = servers.unhide(editing.ip);
				if (hidden != null) hidden.copyNameIconFrom(editing);
				else servers.add(editing, false);
				servers.save();
				tab = Tab.MINE;
			}
			minecraft.gui.setScreen(this);
		};
		minecraft.gui.setScreen(TorchyLoading.themed() ? new TorchyServerFormScreen(this, TorchyServerFormScreen.Mode.ADD, editing, done)
			: new ManageServerScreen(this, Component.translatable("manageServer.add.title"), done, editing));
	}

	private void directJoin() {
		editing = new ServerData(net.minecraft.client.resources.language.I18n.get("selectServer.defaultName"), "", ServerData.Type.OTHER);
		BooleanConsumer done = ok -> {
			if (ok && servers != null && editing != null) {
				ServerData known = servers.get(editing.ip);
				if (known == null) {
					servers.add(editing, true);
					servers.save();
					join(editing);
				} else {
					join(known);
				}
			} else {
				minecraft.gui.setScreen(this);
			}
		};
		minecraft.gui.setScreen(TorchyLoading.themed() ? new TorchyServerFormScreen(this, TorchyServerFormScreen.Mode.DIRECT, editing, done)
			: new DirectJoinServerScreen(this, done, editing));
	}

	private void editServer() {
		ServerData current = selected;
		if (current == null || tab != Tab.MINE) return;
		editing = new ServerData(current.name, current.ip, ServerData.Type.OTHER);
		editing.copyFrom(current);
		BooleanConsumer done = ok -> {
			if (ok && servers != null && editing != null) {
				current.name = editing.name;
				current.ip = editing.ip;
				current.setState(ServerData.State.INITIAL);
				current.setResourcePackStatus(editing.getResourcePackStatus());
				servers.save();
			}
			minecraft.gui.setScreen(this);
		};
		minecraft.gui.setScreen(TorchyLoading.themed() ? new TorchyServerFormScreen(this, TorchyServerFormScreen.Mode.EDIT, editing, done)
			: new ManageServerScreen(this, Component.translatable("manageServer.edit.title"), done, editing));
	}

	private void deleteServer() {
		ServerData current = selected;
		if (current == null || tab != Tab.MINE) return;
		minecraft.gui.setScreen(new ConfirmScreen(ok -> {
			if (ok && servers != null) {
				servers.remove(current);
				servers.save();
				selected = null;
			}
			minecraft.gui.setScreen(this);
		}, Component.translatable("selectServer.deleteQuestion"), Component.translatable("selectServer.deleteWarning", current.name),
			Component.translatable("selectServer.deleteButton"), CommonComponents.GUI_CANCEL));
	}

	private void saveRecommended() {
		ServerData d = selected;
		if (d == null || servers == null || servers.get(d.ip) != null) return;
		servers.add(new ServerData(d.name, d.ip, ServerData.Type.OTHER), false);
		servers.save();
	}

	// ---- input ----

	/** For the in-game test: centre of the element with this label, or null. */
	public int @Nullable [] target(String label) {
		for (Hit hit : hits) if (hit.label.equals(label)) return new int[] {hit.x + hit.w / 2, hit.y + hit.h / 2};
		return null;
	}

	/** For the in-game test. */
	public boolean onRecommendedTab() {
		return tab == Tab.RECOMMENDED;
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() != InputConstants.MOUSE_BUTTON_LEFT) return false;
		// Later hits (the join button) sit on top of the row under them.
		for (int i = hits.size() - 1; i >= 0; i--) {
			Hit hit = hits.get(i);
			if (hit.contains(event.x(), event.y())) {
				hit.action.run();
				return true;
			}
		}
		return super.mouseClicked(event, doubleClick);
	}

	@Override
	public boolean mouseScrolled(double x, double y, double scrollX, double scrollY) {
		scroll -= scrollY * 20;
		return true;
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		List<ServerData> list = shown();
		if (!list.isEmpty() && (event.isDown() || event.isUp())) {
			int i = selected == null ? -1 : list.indexOf(selected);
			int next = Math.max(0, Math.min(list.size() - 1, i + (event.isDown() ? 1 : -1)));
			// Shift+arrows move the server in your list, like in the vanilla screen.
			if (event.hasShiftDown() && tab == Tab.MINE && i >= 0 && next != i && servers != null) {
				servers.swap(i, next);
				servers.save();
			}
			selected = list.get(next);
			int rowTop = next * (ROW_H + 3);
			int view = listBottom - listTop;
			if (rowTop < scroll) scroll = rowTop;
			if (rowTop + ROW_H > scroll + view) scroll = rowTop + ROW_H - view;
			return true;
		}
		if (event.isSelection() && selected != null) {
			join(selected);
			return true;
		}
		if (event.key() == InputConstants.KEY_F5) {
			refresh();
			return true;
		}
		return super.keyPressed(event);
	}
}
