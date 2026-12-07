package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZonedDateTime;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.worldselection.CreateWorldScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.client.gui.screens.worldselection.WorldSelectionList;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.storage.LevelSummary;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;
import pl.torchy.client.mixin.WorldListEntryAccessor;
import pl.torchy.client.mixin.WorldSelectionListAccessor;

/**
 * Singleplayer worlds in the Torchy style. The vanilla world list does the work (loading, backups,
 * locked worlds, editing, deleting, re-creating); this screen only draws it and handles the input.
 */
public final class TorchyWorldsScreen extends Screen {
	private static final int HEADER_H = 32;
	private static final int FOOTER_H = 26;
	private static final int ROW_H = 40;

	/** Lets "Klasyczna lista" open the vanilla screen once without it being replaced by this one. */
	public static boolean openVanillaOnce;

	private record Hit(int x, int y, int w, int h, Runnable action, String label) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	private final Screen parent;
	private final List<Hit> hits = new ArrayList<>();
	private final Anim.Hover hover = new Anim.Hover();
	private @Nullable WorldSelectionList list;
	private @Nullable EditBox search;
	private double scroll;
	private long opened;
	private long listShown;
	private int shownCount = -1;
	private long lastClick;
	private WorldSelectionList.@Nullable WorldListEntry lastClicked;
	private @Nullable Component tooltip;

	// Layout, set every frame.
	private int x0;
	private int y0;
	private int w;
	private int h;
	private int listTop;
	private int listBottom;

	public TorchyWorldsScreen(Screen parent) {
		super(Component.translatable("selectWorld.title"));
		this.parent = parent;
	}

	@Override
	protected void init() {
		if (opened == 0) opened = listShown = System.currentTimeMillis();
		layout();
		int sw = Math.min(160, w / 3);
		search = new EditBox(font, x0 + w - 30 - sw + 16, y0 + 8, sw - 20, 14, search, Component.translatable("selectWorld.search"));
		search.setBordered(false);
		search.setTextColor(Theme.TEXT);
		search.setTextShadow(false);
		search.setHint(Component.literal("Szukaj świata…").withColor(0x6F7593));
		search.setResponder(v -> {
			if (list != null) list.updateFilter(v);
			scroll = 0;
			listShown = System.currentTimeMillis();
			hover.set("scroll", 0);
		});
		addWidget(search);
		// Same as the vanilla screen: a fresh list each time, taking over the levels still loading.
		list = new WorldSelectionList.Builder(minecraft, this)
			.width(width)
			.height(height)
			.filter(search.getValue())
			.oldList(list)
			.onEntrySelect(s -> {
			})
			.onEntryInteract(WorldSelectionList.WorldListEntry::joinWorld)
			.build();
	}

	private void layout() {
		w = Math.min(width - 12, 560);
		h = Math.min(height - 12, 360);
		x0 = (width - w) / 2;
		y0 = (height - h) / 2;
		listTop = y0 + HEADER_H + 8;
		listBottom = y0 + h - FOOTER_H - 4;
	}

	@Override
	public void removed() {
		if (list != null) list.children().forEach(WorldSelectionList.Entry::close);
	}

	@Override
	public void onClose() {
		minecraft.gui.setScreen(parent);
	}

	private List<WorldSelectionList.WorldListEntry> worlds() {
		List<WorldSelectionList.WorldListEntry> out = new ArrayList<>();
		if (list != null) {
			for (WorldSelectionList.Entry e : list.children()) if (e instanceof WorldSelectionList.WorldListEntry we) out.add(we);
		}
		return out;
	}

	private boolean loading() {
		return list == null || ((WorldSelectionListAccessor) list).torchy$current() == null;
	}

	private Optional<WorldSelectionList.WorldListEntry> selected() {
		return list == null ? Optional.empty() : list.getSelectedOpt();
	}

	// ---- drawing ----

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		TorchyTitleScreen.drawScene(g, width, height);
		g.fill(0, 0, width, height, 0x55060712);
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		// Pick up the level list once it finished loading (the vanilla list does this while drawing).
		if (list != null) {
			WorldSelectionListAccessor acc = (WorldSelectionListAccessor) list;
			List<LevelSummary> levels = acc.torchy$poll();
			if (levels != acc.torchy$current()) acc.torchy$handle(levels);
		}
		if (minecraft.gui.screen() != this) return;
		hits.clear();
		tooltip = null;
		hover.frame();
		layout();
		List<WorldSelectionList.WorldListEntry> worlds = worlds();
		if (worlds.size() != shownCount) {
			shownCount = worlds.size();
			listShown = System.currentTimeMillis();
		}

		Anim.beginOpen(g, opened, x0 + w / 2, y0 + h / 2, 0);
		Theme.box(g, x0, y0, w, h, 0xF213182E);
		Theme.frame(g, x0, y0, w, h, 0x40FFB800);
		Theme.topEdge(g, x0, y0, w);
		header(g, mouseX, mouseY, a);
		list(g, worlds, mouseX, mouseY);
		footer(g, mouseX, mouseY);
		Anim.fadeCover(g, opened, x0, y0, w, h, 0x13182E, 0);
		Anim.endOpen(g);
		if (tooltip != null) g.setTooltipForNextFrame(font, font.split(tooltip, 220), mouseX, mouseY);
	}

	private void header(GuiGraphicsExtractor g, int mx, int my, float a) {
		Theme.torch(g, x0 + 10, y0 + 5, 1);
		g.pose().pushMatrix();
		g.pose().translate(x0 + 26, y0 + 8);
		g.pose().scale(2, 2);
		g.text(font, "ŚWIATY", 0, 0, 0xFFF4EFE6, true);
		g.pose().popMatrix();
		int tx = x0 + 26 + font.width("ŚWIATY") * 2 + 6;
		g.text(font, "JEDNOOSOBOWA", tx, y0 + 9, Theme.GOLD, false);
		int n = shownCount < 0 ? 0 : shownCount;
		g.text(font, loading() ? "Wczytywanie…" : n + (n == 1 ? " świat" : n % 10 >= 2 && n % 10 <= 4 && (n % 100 < 10 || n % 100 >= 20) ? " światy" : " światów"),
			tx, y0 + 19, Theme.MUTED, false);

		int bx = x0 + w - 22;
		float hx = hover.get("close", mx >= bx && my >= y0 + 8 && mx < bx + 14 && my < y0 + 22);
		Theme.box(g, bx, y0 + 8, 14, 14, Anim.mix(0x14FFFFFF, 0x55E8394D, hx));
		Theme.frame(g, bx, y0 + 8, 14, 14, Anim.mix(0x40FFFFFF, 0xAAE8394D, hx));
		g.centeredText(font, "×", bx + 7, y0 + 11, Theme.TEXT);
		hits.add(new Hit(bx, y0 + 8, 14, 14, this::onClose, "close"));

		// Search field.
		if (search != null) {
			int sx = search.getX() - 16;
			int sw = search.getWidth() + 20;
			float f = hover.get("search", search.isFocused());
			Theme.box(g, sx, y0 + 7, sw, 16, Anim.mix(0xCC0A0D1C, 0xE60A0D1C, f));
			Theme.frame(g, sx, y0 + 7, sw, 16, Anim.mix(0x22FFFFFF, Theme.GOLD, f));
			// Magnifier.
			g.fill(sx + 5, y0 + 10, sx + 9, y0 + 11, Theme.MUTED);
			g.fill(sx + 4, y0 + 11, sx + 5, y0 + 15, Theme.MUTED);
			g.fill(sx + 9, y0 + 11, sx + 10, y0 + 15, Theme.MUTED);
			g.fill(sx + 5, y0 + 15, sx + 9, y0 + 16, Theme.MUTED);
			g.fill(sx + 10, y0 + 16, sx + 12, y0 + 18, Theme.MUTED);
			search.setY(y0 + 10);
			search.extractRenderState(g, mx, my, a);

			String classic = "Klasyczna lista";
			int cw = font.width(classic) + 10;
			int cx = sx - 6 - cw;
			if (cx > tx(n())) {
				boolean over = mx >= cx && my >= y0 + 8 && mx < cx + cw && my < y0 + 22;
				float hc = hover.get("classic", over);
				Theme.box(g, cx, y0 + 8, cw, 14, Anim.mix(0x14FFFFFF, 0x30FFFFFF, hc));
				Theme.frame(g, cx, y0 + 8, cw, 14, Anim.mix(0x24FFFFFF, 0x80FFB800, hc));
				g.text(font, classic, cx + 5, y0 + 11, Anim.mix(Theme.MUTED, Theme.TEXT, hc), false);
				hits.add(new Hit(cx, y0 + 8, cw, 14, () -> {
					openVanillaOnce = true;
					minecraft.gui.setScreen(new SelectWorldScreen(parent));
				}, "classic"));
				if (over) tooltip = Component.literal("Zwykła lista światów z gry.");
			}
		}
		g.fill(x0 + 1, y0 + HEADER_H, x0 + w - 1, y0 + HEADER_H + 1, 0x14FFFFFF);
	}

	private int n() {
		return Math.max(0, shownCount);
	}

	/** Right edge of the header texts, so the "classic" link does not cover them. */
	private int tx(int n) {
		return x0 + 26 + font.width("ŚWIATY") * 2 + 6 + Math.max(font.width("JEDNOOSOBOWA"), font.width(n + " światów")) + 8;
	}

	private void list(GuiGraphicsExtractor g, List<WorldSelectionList.WorldListEntry> worlds, int mx, int my) {
		int lx = x0 + 8;
		int lw = w - 16;
		int view = listBottom - listTop;
		if (loading()) {
			int cy = (listTop + listBottom) / 2;
			Theme.spinner(g, x0 + w / 2, cy - 8);
			g.centeredText(font, "Wczytywanie światów…", x0 + w / 2, cy + 6, Theme.MUTED);
			return;
		}
		if (worlds.isEmpty()) {
			int cy = (listTop + listBottom) / 2 - 16;
			int bob = (int) Math.round(Math.sin(System.currentTimeMillis() / 400.0) * 2);
			Icons.draw(g, "world", x0 + w / 2 - 16, cy - 30 + bob, 2);
			boolean filtered = search != null && !search.getValue().isEmpty();
			g.centeredText(font, filtered ? "Żaden świat nie pasuje do wyszukiwania" : "Nie masz jeszcze światów", x0 + w / 2, cy + 8, Theme.TEXT);
			g.centeredText(font, filtered ? "Spróbuj innej nazwy." : "Utwórz nowy przyciskiem na dole.", x0 + w / 2, cy + 20, Theme.MUTED);
			return;
		}
		int content = worlds.size() * (ROW_H + 3);
		scroll = Math.max(0, Math.min(scroll, Math.max(0, content - view)));
		int rowW = content > view ? lw - 6 : lw;
		// Smooth scrolling: rows glide after the wheel's target.
		float shown = hover.follow("scroll", (float) scroll, 0.99999);
		g.enableScissor(lx, listTop, lx + lw, listBottom);
		for (int i = 0; i < worlds.size(); i++) {
			int ry = listTop + i * (ROW_H + 3) - Math.round(shown);
			if (ry + ROW_H < listTop || ry > listBottom) continue;
			float e = Anim.easeOut(Anim.progress(listShown, 260, Math.min(i, 10) * 45F));
			row(g, worlds.get(i), i, lx + Math.round((1 - e) * 24), ry, rowW, mx, my);
		}
		g.disableScissor();
		if (content > view) {
			int barH = Math.max(14, view * view / content);
			int barY = listTop + (int) ((view - barH) * (Math.min(shown, content - view) / (content - view)));
			g.fill(lx + lw - 3, listTop, lx + lw - 1, listBottom, 0x14FFFFFF);
			g.fill(lx + lw - 3, barY, lx + lw - 1, barY + barH, 0x99FFB800);
		}
	}

	private void row(GuiGraphicsExtractor g, WorldSelectionList.WorldListEntry entry, int index, int x, int y, int rw, int mx, int my) {
		LevelSummary s = entry.getLevelSummary();
		boolean sel = selected().orElse(null) == entry;
		boolean over = mx >= x && mx < x + rw && my >= Math.max(y, listTop) && my < Math.min(y + ROW_H, listBottom);
		float hv = hover.get("row:" + s.getLevelId(), over);
		float sv = hover.get("sel:" + s.getLevelId(), sel);
		Theme.box(g, x, y, rw, ROW_H, Anim.mix(Anim.mix(0x10FFFFFF, 0x1CFFFFFF, hv), 0x26FF8A00, sv));
		Theme.frame(g, x, y, rw, ROW_H, Anim.mix(Anim.mix(0x14FFFFFF, 0x40FFFFFF, hv), Theme.GOLD, sv));
		int accent = Math.round((ROW_H - 10) * sv);
		if (accent > 0) g.fill(x, y + ROW_H / 2 - accent / 2, x + 2, y + ROW_H / 2 - accent / 2 + accent, Theme.GOLD);
		int top = Math.max(y, listTop);
		int bottom = Math.min(y + ROW_H, listBottom);
		if (bottom > top) {
			hits.add(new Hit(x, top, rw, bottom - top, () -> {
				if (lastClicked == entry && System.currentTimeMillis() - lastClick < 350) entry.joinWorld();
				if (list != null) list.setSelected(entry);
				lastClicked = entry;
				lastClick = System.currentTimeMillis();
			}, "row:" + index));
		}

		// World icon (the screenshot from the last save) in a frame.
		Theme.box(g, x + 4, y + 4, 32, 32, 0xB0050610);
		g.blit(RenderPipelines.GUI_TEXTURED, ((WorldListEntryAccessor) (Object) entry).torchy$icon().textureLocation(), x + 4, y + 4, 0, 0, 32, 32, 32, 32);
		Theme.frame(g, x + 3, y + 3, 34, 34, sel ? Theme.GOLD : 0x40FFB800);

		int right = x + rw - 6;
		int tx = x + 42;
		// Badges on the right: problems first, then hardcore/experimental.
		int bx = right;
		String badge = null;
		int badgeColor = Theme.GOLD;
		if (s.isLocked()) {
			badge = "W użyciu";
			badgeColor = Theme.RED;
		} else if (s.requiresManualConversion() || !s.isCompatible()) {
			badge = "Niezgodny";
			badgeColor = Theme.RED;
		} else if (s.isDowngrade()) {
			badge = "Nowsza wersja";
			badgeColor = Theme.RED;
		} else if (s.isHardcore()) {
			badge = "Hardcore";
			badgeColor = Theme.RED;
		} else if (s.isExperimental()) {
			badge = "Eksperymentalny";
		}
		if (badge != null) {
			int bw = font.width(badge) + 6;
			bx = right - bw;
			Theme.box(g, bx, y + 4, bw, 11, Theme.withAlpha(badgeColor, 0x24));
			Theme.frame(g, bx, y + 4, bw, 11, Theme.withAlpha(badgeColor, 0x80));
			g.text(font, badge, bx + 3, y + 6, badgeColor, false);
			bx -= 6;
		}
		g.text(font, Theme.fit(font, s.getLevelName(), bx - tx), tx, y + 6, 0xFFFFFFFF, false);
		String when = s.getLastPlayed() > 0
			? WorldSelectionList.DATE_FORMAT.format(ZonedDateTime.ofInstant(Instant.ofEpochMilli(s.getLastPlayed()), ZoneId.systemDefault()))
			: "";
		int lineMax = (hv > 0.05F ? right - 54 : right) - tx;
		g.text(font, Theme.fit(font, s.getLevelId() + (when.isEmpty() ? "" : "  ·  " + when), lineMax), tx, y + 18, Theme.MUTED, false);
		g.text(font, Theme.fit(font, s.getInfo().getString(), lineMax), tx, y + 28, 0xFF6F7593, false);

		if (hv > 0.05F && bottom > top && s.primaryActionActive()) {
			int jw = 44;
			int jx = right - jw + Math.round((1 - hv) * 10);
			int jy = y + ROW_H - 18;
			boolean hj = over && mx >= jx && my >= jy && mx < jx + jw && my < jy + 14;
			Theme.button(g, font, "Graj", jx, jy, jw, 14, Theme.ButtonStyle.PRIMARY, true, hover.get("play:" + index, hj));
			if (over && jy >= listTop && jy + 14 <= listBottom) hits.add(new Hit(jx, jy, jw, 14, entry::joinWorld, "play:" + index));
		}
	}

	private void footer(GuiGraphicsExtractor g, int mx, int my) {
		int y = y0 + h - FOOTER_H + 4;
		g.fill(x0 + 1, y - 5, x0 + w - 1, y - 4, 0x14FFFFFF);
		Optional<WorldSelectionList.WorldListEntry> sel = selected();
		LevelSummary s = sel.map(WorldSelectionList.WorldListEntry::getLevelSummary).orElse(null);
		int x = x0 + 8;
		x = button(g, s == null ? "Graj" : s.primaryActionMessage().getString(), x, y, mx, my, s != null && s.primaryActionActive(), Theme.ButtonStyle.PRIMARY,
			() -> selected().ifPresent(WorldSelectionList.WorldListEntry::joinWorld), "play");
		x = button(g, "Nowy świat", x, y, mx, my, true, Theme.ButtonStyle.NORMAL, () -> CreateWorldScreen.openFresh(minecraft, () -> {
			if (list != null) list.returnToScreen();
			else minecraft.gui.setScreen(this);
		}), "create");
		x = button(g, "Edytuj", x, y, mx, my, s != null && s.canEdit(), Theme.ButtonStyle.NORMAL,
			() -> selected().ifPresent(WorldSelectionList.WorldListEntry::editWorld), "edit");
		x = button(g, "Odtwórz", x, y, mx, my, s != null && s.canRecreate(), Theme.ButtonStyle.NORMAL,
			() -> selected().ifPresent(WorldSelectionList.WorldListEntry::recreateWorld), "recreate");
		button(g, "Usuń", x, y, mx, my, s != null && s.canDelete(), Theme.ButtonStyle.DANGER,
			() -> selected().ifPresent(WorldSelectionList.WorldListEntry::deleteWorld), "delete");
		int bw = font.width("Wróć") + 16;
		button(g, "Wróć", x0 + w - 8 - bw, y, mx, my, true, Theme.ButtonStyle.NORMAL, this::onClose, "back");
		if (s != null && s.requiresFileFixing() && my >= y && my < y + 16 && mx < x) {
			tooltip = Component.translatable("selectWorld.requiresFileFixingTooltip.play");
		}
	}

	private int button(GuiGraphicsExtractor g, String label, int x, int y, int mx, int my, boolean active, Theme.ButtonStyle style, Runnable action, String id) {
		int bw = font.width(label) + 16;
		boolean over = active && mx >= x && my >= y && mx < x + bw && my < y + 16;
		Theme.button(g, font, label, x, y, bw, 16, style, active, hover.get("btn:" + id, over));
		if (active) hits.add(new Hit(x, y, bw, 16, action, id));
		return x + bw + 4;
	}

	// ---- input ----

	/** For the in-game test: centre of the element with this label, or null. */
	public int @Nullable [] target(String label) {
		for (Hit hit : hits) if (hit.label.equals(label)) return new int[] {hit.x + hit.w / 2, hit.y + hit.h / 2};
		return null;
	}

	/** For the in-game test. */
	public int worldCount() {
		return worlds().size();
	}

	/** For the in-game test. */
	public @Nullable String selectedId() {
		return selected().map(e -> e.getLevelSummary().getLevelId()).orElse(null);
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() == InputConstants.MOUSE_BUTTON_LEFT) {
			for (int i = hits.size() - 1; i >= 0; i--) {
				Hit hit = hits.get(i);
				if (hit.contains(event.x(), event.y())) {
					if (search != null && !hit.label.equals("classic")) search.setFocused(false);
					hit.action.run();
					return true;
				}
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
		List<WorldSelectionList.WorldListEntry> worlds = worlds();
		if (!worlds.isEmpty() && (event.isDown() || event.isUp()) && list != null) {
			int i = worlds.indexOf(selected().orElse(null));
			int next = Math.max(0, Math.min(worlds.size() - 1, i + (event.isDown() ? 1 : -1)));
			list.setSelected(worlds.get(next));
			int rowTop = next * (ROW_H + 3);
			int view = listBottom - listTop;
			if (rowTop < scroll) scroll = rowTop;
			if (rowTop + ROW_H > scroll + view) scroll = rowTop + ROW_H - view;
			return true;
		}
		if (event.isSelection() && selected().isPresent() && (search == null || !search.isFocused() || event.key() == InputConstants.KEY_RETURN)) {
			selected().get().joinWorld();
			return true;
		}
		if (event.key() == InputConstants.KEY_F5 && list != null) {
			list.reloadWorldList();
			return true;
		}
		return super.keyPressed(event);
	}
}
