package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.util.FormattedCharSequence;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;
import pl.torchy.client.TorchyClient;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.hud.Category;
import pl.torchy.client.hud.Module;
import pl.torchy.client.hud.Modules;
import pl.torchy.client.hud.OptionRow;

/**
 * TORCHY MODS (Right Shift): categories on the left, module tiles in the
 * middle and the settings of the selected module on the right.
 */
public final class TorchyMenuScreen extends Screen {
	private static final int HEADER_H = 32;
	private static final int HELP_H = 15;
	private static final int TILE_H = 30;
	private static final int GAP = 4;

	private final @Nullable Screen parent;
	private final List<Hit> hits = new ArrayList<>();
	private String search = "";
	private boolean searchFocused;
	private @Nullable Category tab;
	private Module selected = Modules.ALL.get(0);
	private double scroll;
	private double detailScroll;
	private int detailContent;
	private @Nullable Module dragging;
	private int dragX;
	private int dragW;

	// Layout, set every frame.
	private int x0;
	private int y0;
	private int w;
	private int h;
	private int sideW;
	private int bodyTop;
	private int bodyBottom;
	private int gridX;
	private int gridW;
	private int detailX;
	private int detailW;
	private int clipTop;
	private int clipBottom;

	/** Clickable area; {@code slider} non-null makes it draggable. */
	private record Hit(int x, int y, int w, int h, Runnable action, @Nullable Module slider, String label) {
		Hit(int x, int y, int w, int h, Runnable action, @Nullable Module slider) {
			this(x, y, w, h, action, slider, "");
		}

		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	public TorchyMenuScreen(@Nullable Screen parent) {
		super(Component.literal("Torchy Mods"));
		this.parent = parent;
	}

	/** Opens with the given module selected. */
	public TorchyMenuScreen(@Nullable Screen parent, Module select) {
		this(parent);
		this.selected = select;
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	/**
	 * Since 26.3 (SDL3) typed characters only arrive while text input is switched on, so the search box
	 * turns it on when focused and off again when it loses focus or the screen closes.
	 */
	/** For the in-game test. */
	public boolean searchFocused() {
		return searchFocused;
	}

	private void setSearchFocused(boolean focused) {
		if (searchFocused == focused) return;
		searchFocused = focused;
		minecraft.onTextInputFocusChange(this, focused);
	}

	@Override
	public void removed() {
		setSearchFocused(false);
		super.removed();
	}

	@Override
	public void onClose() {
		TorchyConfig.get().save();
		if (parent instanceof TorchyTitleScreen && !Modules.THEME.torchyTitle()) {
			minecraft.gui.setScreen(new TitleScreen());
		} else if (parent != null && parent.getClass() == TitleScreen.class && Modules.THEME.torchyTitle()) {
			minecraft.gui.setScreen(new TorchyTitleScreen());
		} else {
			minecraft.gui.setScreen(parent);
		}
	}

	private List<Module> visible() {
		String q = search.toLowerCase(Locale.ROOT).trim();
		List<Module> out = new ArrayList<>();
		for (Module m : Modules.ALL) {
			if (tab != null && m.category != tab) continue;
			if (!q.isEmpty() && !m.name.toLowerCase(Locale.ROOT).contains(q) && !m.description.toLowerCase(Locale.ROOT).contains(q)) continue;
			out.add(m);
		}
		return out;
	}

	private static boolean glass() {
		return Modules.THEME.transparentMenu();
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		if (minecraft.level == null) {
			TorchyTitleScreen.drawScene(g, width, height);
			g.fill(0, 0, width, height, 0x55060712);
			return;
		}
		boolean glass = glass();
		g.fillGradient(0, 0, width, height, glass ? 0x40060712 : 0x88060712, glass ? 0x70060712 : 0xB0060712);
	}

	/** Window background: follows the Torchy Theme slider when the option is on. */
	private static int windowColor() {
		if (!glass()) return 0xF213182E;
		return Theme.withAlpha(Theme.NAVY2, 0x58 + Theme.panelAlpha() * 0x98 / 255);
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		hits.clear();
		w = Math.min(width - 12, 580);
		h = Math.min(height - 12, 350);
		x0 = (width - w) / 2;
		y0 = (height - h) / 2;
		bodyTop = y0 + HEADER_H + 5;
		bodyBottom = y0 + h - HELP_H - 5;
		sideW = w < 470 ? 76 : 92;
		detailW = w < 470 ? 132 : Math.min(172, w / 3);
		gridX = x0 + 8 + sideW + 7;
		detailX = x0 + w - 8 - detailW;
		gridW = detailX - 9 - gridX;

		// Window with the launcher's warm top edge.
		Theme.box(g, x0, y0, w, h, windowColor());
		Theme.frame(g, x0, y0, w, h, 0x40FFB800);
		g.fill(x0 + 1, y0, x0 + w / 3, y0 + 1, Theme.ORANGE);
		g.fill(x0 + w / 3, y0, x0 + w * 2 / 3, y0 + 1, Theme.GOLD);
		g.fill(x0 + w * 2 / 3, y0, x0 + w - 1, y0 + 1, Theme.RED);

		header(g, mouseX, mouseY);
		sidebar(g, x0 + 8, mouseX, mouseY);
		grid(g, mouseX, mouseY);
		details(g, mouseX, mouseY);
		help(g);
	}

	// ---- header ----

	private void header(GuiGraphicsExtractor g, int mx, int my) {
		Theme.torch(g, x0 + 10, y0 + 5, 1);
		g.pose().pushMatrix();
		g.pose().translate(x0 + 26, y0 + 8);
		g.pose().scale(2, 2);
		g.text(font, "TORCHY", 0, 0, 0xFFF4EFE6, true);
		g.pose().popMatrix();
		int tx = x0 + 26 + font.width("TORCHY") * 2 + 5;
		g.text(font, "MODS", tx, y0 + 9, Theme.GOLD, false);
		String sub = "Client " + TorchyClient.version();
		g.text(font, sub, tx, y0 + 19, Theme.MUTED, false);

		// Close.
		int bx = x0 + w - 22;
		boolean hoverX = mx >= bx && my >= y0 + 8 && mx < bx + 14 && my < y0 + 22;
		Theme.box(g, bx, y0 + 8, 14, 14, hoverX ? 0x40FFFFFF : 0x14FFFFFF);
		Theme.frame(g, bx, y0 + 8, 14, 14, 0x40FFFFFF);
		g.centeredText(font, "×", bx + 7, y0 + 11, Theme.TEXT);
		hits.add(new Hit(bx, y0 + 8, 14, 14, this::onClose, null, "close"));

		// Edit HUD.
		String edit = "Edytuj HUD";
		int ew = font.width(edit) + 12;
		int ex = bx - 6 - ew;
		boolean hoverE = mx >= ex && my >= y0 + 8 && mx < ex + ew && my < y0 + 22;
		if (editorAvailable()) {
			Theme.box(g, ex, y0 + 8, ew, 14, hoverE ? Theme.GOLD : Theme.ORANGE);
			g.fill(ex + 1, y0 + 9, ex + ew - 1, y0 + 14, hoverE ? 0xFFFFD76A : Theme.GOLD);
			g.text(font, edit, ex + 6, y0 + 11, 0xFF2A1404, false);
			hits.add(new Hit(ex, y0 + 8, ew, 14, this::openEditor, null));
		} else {
			Theme.box(g, ex, y0 + 8, ew, 14, 0x24FFFFFF);
			g.text(font, edit, ex + 6, y0 + 11, 0xFF6F7593, false);
			if (hoverE) g.setTooltipForNextFrame(font, font.split(Component.literal("Edytor HUD działa w świecie: wejdź do gry i naciśnij L w tym menu."), 180), mx, my);
		}

		// Search.
		int sx = Math.max(tx + Math.max(font.width("MODS"), font.width(sub)) + 12, gridX);
		int sw = Math.min(ex - 8 - sx, 220);
		if (sw > 60) {
			int sy = y0 + 8;
			Theme.box(g, sx, sy, sw, 15, 0xA6050610);
			Theme.frame(g, sx, sy, sw, 15, searchFocused ? Theme.GOLD : 0x40FFB800);
			Theme.frame(g, sx + 5, sy + 4, 6, 6, Theme.MUTED);
			g.fill(sx + 10, sy + 10, sx + 12, sy + 12, Theme.MUTED);
			String shown = search.isEmpty() ? "Szukaj modów…" : search;
			g.text(font, Theme.fit(font, shown, sw - 24), sx + 17, sy + 4, search.isEmpty() ? 0xFF8D92AD : Theme.TEXT, false);
			if (searchFocused && (System.currentTimeMillis() / 500) % 2 == 0) {
				int cx = sx + 17 + (search.isEmpty() ? 0 : font.width(search)) + 1;
				g.fill(cx, sy + 3, cx + 1, sy + 12, Theme.GOLD);
			}
			hits.add(new Hit(sx, sy, sw, 15, () -> setSearchFocused(true), null, "search"));
		}
		g.fill(x0 + 1, y0 + HEADER_H, x0 + w - 1, y0 + HEADER_H + 1, 0x14FFFFFF);
	}

	/** The HUD editor needs a loaded world (item icons and the map come from it). */
	private boolean editorAvailable() {
		return minecraft.level != null;
	}

	private void openEditor() {
		if (!editorAvailable()) return;
		TorchyConfig.get().save();
		minecraft.gui.setScreen(new HudEditorScreen(this));
	}

	// ---- sidebar ----

	private void sidebar(GuiGraphicsExtractor g, int sx, int mx, int my) {
		int sw = sideW;
		int y = bodyTop;
		g.text(font, "KATEGORIE", sx + 2, y + 1, 0xFF6F7593, false);
		y += 12;
		List<Category> cats = new ArrayList<>();
		cats.add(null);
		cats.addAll(List.of(Category.values()));
		for (Category c : cats) {
			String label = c == null ? "Wszystkie" : c.label;
			long n = c == null ? Modules.ALL.size() : Modules.ALL.stream().filter(m -> m.category == c).count();
			boolean on = tab == c;
			boolean hover = mx >= sx && my >= y && mx < sx + sw && my < y + 17;
			if (on) {
				Theme.box(g, sx, y, sw, 17, Theme.ORANGE);
				g.fill(sx + 1, y + 1, sx + sw - 1, y + 8, Theme.GOLD);
			} else if (hover) {
				Theme.box(g, sx, y, sw, 17, 0x1FFFFFFF);
			}
			g.text(font, label, sx + 6, y + 5, on ? 0xFF2A1404 : Theme.TEXT, false);
			String num = String.valueOf(n);
			g.text(font, num, sx + sw - 6 - font.width(num), y + 5, on ? 0xB02A1404 : Theme.MUTED, false);
			final Category picked = c;
			hits.add(new Hit(sx, y, sw, 17, () -> {
				tab = picked;
				scroll = 0;
			}, null));
			y += 19;
		}

		// Summary and quick actions.
		y += 6;
		long on = Modules.ALL.stream().filter(Module::enabled).count();
		Theme.box(g, sx, y, sw, 30, 0x24000000);
		Theme.frame(g, sx, y, sw, 30, 0x14FFFFFF);
		g.pose().pushMatrix();
		g.pose().translate(sx + 6, y + 5);
		g.pose().scale(1.5F, 1.5F);
		g.text(font, String.valueOf(on), 0, 0, Theme.GOLD, true);
		g.pose().popMatrix();
		g.text(font, "/ " + Modules.ALL.size(), sx + 9 + Math.round(font.width(String.valueOf(on)) * 1.5F), y + 8, Theme.MUTED, false);
		g.text(font, "włączonych", sx + 6, y + 19, Theme.MUTED, false);
		y += 36;
		y = smallButton(g, "Resetuj HUD", sx, y, sw, mx, my, () -> {
			for (Module m : Modules.ALL) if (m.isHud()) m.resetPosition();
			TorchyConfig.get().save();
		});
		smallButton(g, "Wyłącz wszystko", sx, y, sw, mx, my, () -> {
			for (Module m : Modules.ALL) if (m != Modules.THEME) m.setEnabled(false);
			TorchyConfig.get().save();
		});
	}

	private int smallButton(GuiGraphicsExtractor g, String label, int x, int y, int bw, int mx, int my, Runnable action) {
		if (y + 15 > bodyBottom) return y;
		boolean hover = mx >= x && my >= y && mx < x + bw && my < y + 15;
		Theme.box(g, x, y, bw, 15, hover ? 0xF2343754 : 0xD924273E);
		Theme.frame(g, x, y, bw, 15, hover ? 0x66FFB800 : 0x1FFFFFFF);
		g.centeredText(font, Theme.fit(font, label, bw - 4), x + bw / 2, y + 4, Theme.TEXT);
		hits.add(new Hit(x, y, bw, 15, action, null));
		return y + 18;
	}

	// ---- tiles ----

	private int columns() {
		return Math.max(1, (gridW + GAP) / (118 + GAP));
	}

	private void grid(GuiGraphicsExtractor g, int mx, int my) {
		List<Module> list = visible();
		int cols = columns();
		int tileW = (gridW - (cols - 1) * GAP) / cols;
		int top = bodyTop;
		String title = tab == null ? "WSZYSTKIE MODUŁY" : tab.label.toUpperCase(Locale.ROOT);
		g.text(font, title, gridX + 2, top + 1, 0xFF6F7593, false);
		String hint = String.valueOf(list.size());
		g.text(font, hint, gridX + gridW - font.width(hint), top + 1, 0xFF6F7593, false);
		int gridTop = top + 12;
		int rows = (list.size() + cols - 1) / cols;
		int content = rows * (TILE_H + GAP);
		int view = bodyBottom - gridTop;
		scroll = Math.max(0, Math.min(scroll, Math.max(0, content - view)));
		clipTop = gridTop;
		clipBottom = bodyBottom;
		g.enableScissor(gridX - 1, gridTop, gridX + gridW + 1, bodyBottom);
		for (int i = 0; i < list.size(); i++) {
			int tx = gridX + (i % cols) * (tileW + GAP);
			int ty = gridTop + (i / cols) * (TILE_H + GAP) - (int) scroll;
			tile(g, list.get(i), tx, ty, tileW, mx, my);
		}
		g.disableScissor();
		if (list.isEmpty()) g.centeredText(font, "Brak modów dla „" + search + "”", gridX + gridW / 2, gridTop + 20, Theme.MUTED);
		if (content > view) {
			int barH = Math.max(12, view * view / content);
			int barY = gridTop + (int) ((view - barH) * (scroll / (content - view)));
			g.fill(gridX + gridW + 3, gridTop, gridX + gridW + 5, bodyBottom, 0x14FFFFFF);
			g.fill(gridX + gridW + 3, barY, gridX + gridW + 5, barY + barH, 0x99FFB800);
		}
	}

	private void addClipped(Hit hit) {
		int top = Math.max(hit.y, clipTop);
		int bottom = Math.min(hit.y + hit.h, clipBottom);
		if (bottom > top) hits.add(new Hit(hit.x, top, hit.w, bottom - top, hit.action, hit.slider, hit.label));
	}

	private void tile(GuiGraphicsExtractor g, Module m, int x, int y, int tw, int mx, int my) {
		if (y > clipBottom || y + TILE_H < clipTop) return;
		boolean on = m.enabled();
		boolean sel = m == selected;
		boolean hover = mx >= x && my >= Math.max(y, clipTop) && mx < x + tw && my < Math.min(y + TILE_H, clipBottom);
		Theme.box(g, x, y, tw, TILE_H, on ? 0x26FF8A00 : (hover ? 0x1CFFFFFF : 0x10FFFFFF));
		Theme.frame(g, x, y, tw, TILE_H, sel ? Theme.GOLD : on ? 0x50FFB800 : (hover ? 0x30FFFFFF : 0x14FFFFFF));
		if (sel) g.fill(x, y + 4, x + 2, y + TILE_H - 4, Theme.GOLD);
		addClipped(new Hit(x, y, tw, TILE_H, () -> {
			selected = m;
			detailScroll = 0;
		}, null, "tile:" + m.id));

		Theme.box(g, x + 5, y + 5, 20, 20, 0x99050610);
		Theme.frame(g, x + 5, y + 5, 20, 20, on ? 0x66FFB800 : 0x22FFFFFF);
		Icons.draw(g, m.id, x + 7, y + 7, 1);

		int tgx = x + tw - 25;
		Theme.toggle(g, tgx, y + 10, on);
		addClipped(new Hit(tgx - 3, y + 6, 26, 18, () -> {
			m.setEnabled(!m.enabled());
			selected = m;
			TorchyConfig.get().save();
		}, null, "toggle:" + m.id));

		int textX = x + 30;
		int textMax = tgx - 4 - textX;
		g.text(font, Theme.fit(font, m.name, textMax), textX, y + 6, on ? 0xFFFFFFFF : Theme.TEXT, false);
		g.text(font, Theme.fit(font, m.description, textMax), textX, y + 17, Theme.MUTED, false);
	}

	// ---- details ----

	private void details(GuiGraphicsExtractor g, int mx, int my) {
		Module m = selected;
		int x = detailX;
		int dw = detailW;
		Theme.box(g, x, bodyTop, dw, bodyBottom - bodyTop, 0x30000000);
		Theme.frame(g, x, bodyTop, dw, bodyBottom - bodyTop, 0x1CFFFFFF);
		clipTop = bodyTop + 1;
		clipBottom = bodyBottom - 1;
		int view = clipBottom - clipTop;
		detailScroll = Math.max(0, Math.min(detailScroll, Math.max(0, detailContent - view)));
		g.enableScissor(x + 1, clipTop, x + dw - 1, clipBottom);
		int top = bodyTop + 7 - (int) detailScroll;
		int y = top;
		int ix = x + 8;
		int iw = dw - 16;

		// Big icon, name, chips.
		Theme.box(g, ix, y, 36, 36, 0xB0050610);
		Theme.frame(g, ix, y, 36, 36, m.enabled() ? Theme.GOLD : 0x40FFB800);
		Icons.draw(g, m.id, ix + 2, y + 2, 2);
		int nx = ix + 42;
		List<FormattedCharSequence> nameLines = font.split(Component.literal(m.name), iw - 42);
		int ny = y + 2;
		for (int i = 0; i < Math.min(2, nameLines.size()); i++) {
			g.text(font, nameLines.get(i), nx, ny, 0xFFFFFFFF, true);
			ny += 10;
		}
		int cx = nx;
		cx += Theme.chip(g, font, m.category.label, cx, ny + 1) + 3;
		if (m.shortcut != null && cx + font.width(m.shortcut) + 6 < ix + iw) Theme.chip(g, font, m.shortcut, cx, ny + 1);
		y += 42;

		// On/off switch.
		boolean on = m.enabled();
		boolean hoverT = mx >= ix && my >= y && mx < ix + iw && my < y + 18 && my >= clipTop && my < clipBottom;
		Theme.box(g, ix, y, iw, 18, on ? 0x33FF8A00 : (hoverT ? 0x26FFFFFF : 0x14FFFFFF));
		Theme.frame(g, ix, y, iw, 18, on ? 0x80FFB800 : 0x22FFFFFF);
		g.text(font, on ? "Włączony" : "Wyłączony", ix + 6, y + 5, on ? Theme.GOLD : Theme.MUTED, false);
		Theme.toggle(g, ix + iw - 26, y + 4, on);
		addClipped(new Hit(ix, y, iw, 18, () -> {
			m.setEnabled(!m.enabled());
			TorchyConfig.get().save();
		}, null));
		y += 24;

		// Description.
		for (FormattedCharSequence line : font.split(Component.literal(m.details), iw)) {
			g.text(font, line, ix, y, 0xFFC3C6D8, false);
			y += 10;
		}
		y += 6;

		// Slider.
		if (m.hasSlider()) {
			String label = m.sliderLabel();
			String value = m.sliderValue();
			g.text(font, label, ix, y, Theme.MUTED, false);
			g.text(font, value, ix + iw - font.width(value), y, Theme.GOLD, false);
			y += 11;
			Theme.slider(g, ix + 3, y, iw - 6, m.slider());
			final int tX = ix + 3;
			final int tW = iw - 6;
			addClipped(new Hit(ix - 1, y - 3, iw + 2, 13, () -> {
				dragX = tX;
				dragW = tW;
			}, m));
			y += 14;
		}

		// Options.
		for (OptionRow row : m.options()) {
			g.text(font, row.label(), ix, y, Theme.MUTED, false);
			y += 11;
			y = optionChips(g, m, row, ix, y, iw) + 4;
		}
		if (m == Modules.CROSSHAIR) {
			Modules.CROSSHAIR.preview(g, ix, y, iw, 34);
			y += 40;
		}

		// Actions.
		if (m.isHud()) {
			y = detailButton(g, "Przywróć położenie", ix, y, iw, mx, my, () -> {
				m.resetPosition();
				TorchyConfig.get().save();
			});
			if (editorAvailable()) y = detailButton(g, "Ustaw w edytorze HUD", ix, y, iw, mx, my, this::openEditor);
		}
		if (m == Modules.MINIMAP && minecraft.level != null) {
			String world = TorchyClient.worldKey(minecraft);
			int n = TorchyConfig.get().waypoints(world).size();
			y = detailButton(g, "Usuń punkty świata (" + n + ")", ix, y, iw, mx, my, () -> {
				TorchyConfig.get().clearWaypoints(world);
				TorchyConfig.get().save();
			});
		}
		g.disableScissor();
		detailContent = y - top + 6;
		if (detailContent > view) {
			int barH = Math.max(12, view * view / detailContent);
			int barY = clipTop + (int) ((view - barH) * (detailScroll / (detailContent - view)));
			g.fill(x + dw - 3, barY, x + dw - 1, barY + barH, 0x99FFB800);
		}
	}

	private int detailButton(GuiGraphicsExtractor g, String label, int x, int y, int bw, int mx, int my, Runnable action) {
		boolean hover = mx >= x && my >= y && mx < x + bw && my < y + 15 && my >= clipTop && my < clipBottom;
		Theme.box(g, x, y, bw, 15, hover ? 0xF2343754 : 0xD924273E);
		Theme.frame(g, x, y, bw, 15, hover ? 0x66FFB800 : 0x1FFFFFFF);
		g.centeredText(font, Theme.fit(font, label, bw - 6), x + bw / 2, y + 4, Theme.TEXT);
		addClipped(new Hit(x, y, bw, 15, action, null));
		return y + 18;
	}

	/** Choice chips or colour swatches, wrapping onto new lines. Returns the y below them. */
	private int optionChips(GuiGraphicsExtractor g, Module m, OptionRow row, int x, int y, int maxW) {
		int selectedIdx = m.option(row.key(), row.fallback());
		int ox = x;
		for (int i = 0; i < row.size(); i++) {
			final int idx = i;
			if (row.swatches() != null) {
				if (ox + 13 > x + maxW) {
					ox = x;
					y += 15;
				}
				int c = 0xFF000000 | row.swatches()[i];
				g.fill(ox, y, ox + 12, y + 12, i == selectedIdx ? 0xFFFFFFFF : 0x40FFFFFF);
				g.fill(ox + 1, y + 1, ox + 11, y + 11, c);
				addClipped(new Hit(ox, y, 12, 12, () -> m.setOption(row.key(), idx), null));
				ox += 15;
			} else {
				String v = row.values().get(i);
				int vw = font.width(v) + 8;
				if (ox > x && ox + vw > x + maxW) {
					ox = x;
					y += 14;
				}
				boolean sel = i == selectedIdx;
				Theme.box(g, ox, y, vw, 12, sel ? 0x33FFB800 : 0x14FFFFFF);
				Theme.frame(g, ox, y, vw, 12, sel ? Theme.GOLD : 0x22FFFFFF);
				g.text(font, v, ox + 4, y + 2, sel ? Theme.GOLD : Theme.TEXT, false);
				addClipped(new Hit(ox, y, vw, 12, () -> m.setOption(row.key(), idx), null));
				ox += vw + 3;
			}
		}
		return y + 14;
	}

	// ---- help ----

	private void help(GuiGraphicsExtractor g) {
		int hy = y0 + h - HELP_H;
		g.fill(x0 + 1, hy, x0 + w - 1, y0 + h - 1, 0x66050610);
		g.fill(x0 + 1, hy, x0 + w - 1, hy + 1, 0x30FFB800);
		int x = x0 + 8;
		int y = hy + 4;
		x = kbd(g, "PRAWY SHIFT", x, y);
		x = keyText(g, " zamknij   ", x, y);
		x = kbd(g, "L", x, y);
		x = keyText(g, " edytor HUD   ", x, y);
		x = kbd(g, "CTRL+F", x, y);
		x = keyText(g, " szukaj   ", x, y);
		String tip = "Przełącznik na kafelku włącza moduł";
		if (x + font.width(tip) < x0 + w - 8) keyText(g, tip, x, y);
	}

	private int keyText(GuiGraphicsExtractor g, String s, int x, int y) {
		g.text(font, s, x, y, Theme.MUTED, false);
		return x + font.width(s);
	}

	private int kbd(GuiGraphicsExtractor g, String s, int x, int y) {
		int kw = font.width(s) + 6;
		Theme.box(g, x, y - 2, kw, 11, 0x1FFFFFFF);
		g.fill(x + 1, y + 8, x + kw - 1, y + 9, 0x40FFFFFF);
		g.text(font, s, x + 3, y, Theme.TEXT, false);
		return x + kw;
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
		setSearchFocused(false);
		for (int i = hits.size() - 1; i >= 0; i--) {
			Hit hit = hits.get(i);
			if (!hit.contains(event.x(), event.y())) continue;
			hit.action.run();
			if (hit.slider != null) {
				dragging = hit.slider;
				updateSlider(event.x());
			}
			return true;
		}
		return super.mouseClicked(event, doubleClick);
	}

	private void updateSlider(double mouseX) {
		if (dragging == null || dragW <= 0) return;
		dragging.setSlider((float) ((mouseX - dragX) / (dragW - 1)));
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (dragging != null) {
			updateSlider(event.x());
			return true;
		}
		return super.mouseDragged(event, dx, dy);
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent event) {
		if (dragging != null) {
			dragging.onSliderChanged();
			dragging = null;
			TorchyConfig.get().save();
			return true;
		}
		return super.mouseReleased(event);
	}

	@Override
	public boolean mouseScrolled(double x, double y, double scrollX, double scrollY) {
		if (x >= detailX) detailScroll -= scrollY * 16;
		else scroll -= scrollY * 18;
		return true;
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		if (event.key() == InputConstants.KEY_F && event.hasControlDownWithQuirk()) {
			setSearchFocused(true);
			return true;
		}
		if (searchFocused) {
			if (event.key() == InputConstants.KEY_BACKSPACE) {
				if (!search.isEmpty()) search = search.substring(0, search.offsetByCodePoints(search.length(), -1));
				scroll = 0;
				return true;
			}
			if (event.isEscape() || event.isConfirmation()) {
				setSearchFocused(false);
				return true;
			}
			return true;
		}
		if (event.key() == InputConstants.KEY_L) {
			openEditor();
			return true;
		}
		if (TorchyClient.isMenuKey(event)) {
			onClose();
			return true;
		}
		return super.keyPressed(event);
	}

	@Override
	public boolean charTyped(CharacterEvent event) {
		if (!searchFocused || !event.isAllowedChatCharacter()) return false;
		if (search.length() < 32) {
			search += event.codepointAsString();
			scroll = 0;
		}
		return true;
	}
}
