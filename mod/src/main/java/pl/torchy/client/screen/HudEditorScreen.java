package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.hud.HudLayout;
import pl.torchy.client.hud.Module;
import pl.torchy.client.hud.Modules;

/**
 * GUI Editor: drag HUD elements anywhere. They snap to the screen edges, the centre and the edges
 * of other elements (hold Shift or switch it off for free placement). Mouse wheel resizes, arrow keys
 * nudge by one pixel, right click hides, and the Elementy panel switches elements on and off.
 */
public final class HudEditorScreen extends Screen {
	private static final int SNAP = 4;
	/** Remembered while the game runs. */
	private static boolean snapping = true;
	private static boolean panelOpen;

	private final @Nullable Screen parent;
	private final List<Hit> hits = new ArrayList<>();
	private @Nullable Module dragging;
	private @Nullable Module selected;
	private double offX;
	private double offY;
	private int guideX = -1;
	private int guideY = -1;
	private long scaleShownUntil;
	private double panelScroll;

	private record Hit(int x, int y, int w, int h, Runnable action, String label) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	public HudEditorScreen(@Nullable Screen parent) {
		super(Component.literal("Torchy GUI Editor"));
		this.parent = parent;
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void onClose() {
		TorchyConfig.get().save();
		minecraft.gui.setScreen(parent);
	}

	private boolean preview(Module m) {
		return !m.hasContent(minecraft);
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		g.fill(0, 0, width, height, 0x55060712);
		for (int x = 0; x < width; x += 20) g.fill(x, 0, x + 1, height, 0x0CFFFFFF);
		for (int y = 0; y < height; y += 20) g.fill(0, y, width, y + 1, 0x0CFFFFFF);
		g.fill(width / 2, 0, width / 2 + 1, height, 0x22FFB800);
		g.fill(0, height / 2, width, height / 2 + 1, 0x22FFB800);
	}

	private HudLayout.@Nullable Placed at(double mx, double my) {
		var placed = HudLayout.layout(minecraft, width, height, true, dragging);
		for (int i = placed.size() - 1; i >= 0; i--) {
			int[] b = placed.get(i).b();
			if (mx >= b[0] && my >= b[1] && mx < b[0] + b[2] && my < b[1] + b[3]) return placed.get(i);
		}
		return null;
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		hits.clear();
		boolean overUi = overUi(mouseX, mouseY);
		HudLayout.@Nullable Placed hovered = overUi ? null : at(mouseX, mouseY);
		for (HudLayout.Placed p : HudLayout.layout(minecraft, width, height, true, dragging)) {
			Module m = p.module();
			int[] b = p.b();
			HudLayout.draw(g, minecraft, m, b, p.preview());
			boolean hover = m == dragging || (hovered != null && hovered.module() == m);
			boolean sel = m == selected;
			Theme.frame(g, b[0] - 2, b[1] - 2, b[2] + 4, b[3] + 4, sel || hover ? Theme.GOLD : 0x66FFB800);
			if (sel) {
				// Corner marks on the selected element.
				for (int[] c : new int[][] {{b[0] - 3, b[1] - 3}, {b[0] + b[2] + 1, b[1] - 3}, {b[0] - 3, b[1] + b[3] + 1}, {b[0] + b[2] + 1, b[1] + b[3] + 1}}) {
					g.fill(c[0], c[1], c[0] + 3, c[1] + 3, Theme.GOLD);
				}
			}
			if (hover || sel) {
				String label = m.name + "  " + Math.round(m.state().hudScale * 100) + "%";
				int lw = font.width(label) + 6;
				int ly = b[1] > 14 ? b[1] - 13 : b[1] + b[3] + 3;
				int lx = Math.min(b[0], width - lw - 2);
				boolean bright = hover || System.currentTimeMillis() < scaleShownUntil;
				Theme.box(g, lx, ly, lw, 11, bright ? Theme.GOLD : 0xE0FF8A00);
				g.text(font, label, lx + 3, ly + 2, 0xFF2A1404, false);
			}
		}
		if (guideX >= 0) g.fill(guideX, 0, guideX + 1, height, Theme.GOLD);
		if (guideY >= 0) g.fill(0, guideY, width, guideY + 1, Theme.GOLD);

		toolbar(g, mouseX, mouseY);
		if (panelOpen) panel(g, mouseX, mouseY);
	}

	// ---- toolbar and panel ----

	private int toolbarY() {
		return height - 58;
	}

	private boolean overUi(double mx, double my) {
		for (Hit h : hits) if (h.contains(mx, my)) return true;
		int ty = toolbarY();
		if (my >= ty - 15 && my < ty + 16) return true;
		return panelOpen && mx < panelW() + 8 && my >= 8 && my < ty - 20;
	}

	private void toolbar(GuiGraphicsExtractor g, int mx, int my) {
		int ty = toolbarY();
		String[] labels = {
			panelOpen ? "Elementy ▾" : "Elementy ▸",
			"Przyciąganie: " + (snapping ? "wł." : "wył."),
			"Resetuj wszystko",
			"Gotowe"};
		String[] ids = {"panel", "snap", "reset", "done"};
		Runnable[] actions = {
			() -> panelOpen = !panelOpen,
			() -> snapping = !snapping,
			() -> {
				for (Module m : Modules.ALL) m.resetPosition();
				TorchyConfig.get().save();
			},
			this::onClose};
		int total = -4;
		for (String l : labels) total += font.width(l) + 16 + 4;
		int x = (width - total) / 2;
		for (int i = 0; i < labels.length; i++) {
			int bw = font.width(labels[i]) + 16;
			boolean hover = mx >= x && my >= ty && mx < x + bw && my < ty + 16;
			boolean primary = i == labels.length - 1;
			if (primary) {
				Theme.box(g, x, ty, bw, 16, hover ? Theme.GOLD : Theme.ORANGE);
				g.fill(x + 1, ty + 1, x + bw - 1, ty + 7, hover ? 0xFFFFD76A : Theme.GOLD);
				g.text(font, labels[i], x + 8, ty + 4, 0xFF2A1404, false);
			} else {
				boolean on = (i == 0 && panelOpen) || (i == 1 && snapping);
				Theme.box(g, x, ty, bw, 16, hover ? 0xF2343754 : 0xE00D1021);
				Theme.frame(g, x, ty, bw, 16, on ? Theme.GOLD_LINE : hover ? 0x66FFB800 : 0x24FFFFFF);
				g.text(font, labels[i], x + 8, ty + 4, on ? Theme.GOLD : Theme.TEXT, false);
			}
			hits.add(new Hit(x, ty, bw, 16, actions[i], ids[i]));
			x += bw + 4;
		}
		String tip = "Kółko: rozmiar  ·  Strzałki: o 1 px (Shift: 10)  ·  Shift: bez przyciągania  ·  PPM: ukryj  ·  R: reset zaznaczonego";
		if (font.width(tip) > width - 12) tip = "Kółko: rozmiar  ·  Strzałki: przesuń  ·  PPM: ukryj";
		int tw = font.width(tip) + 12;
		Theme.box(g, (width - tw) / 2, ty - 15, tw, 12, 0xC00D1021);
		g.centeredText(font, tip, width / 2, ty - 13, 0xFFB9BED6);
	}

	private int panelW() {
		return 150;
	}

	private void panel(GuiGraphicsExtractor g, int mx, int my) {
		int px = 8;
		int py = 8;
		int pw = panelW();
		int ph = toolbarY() - 20 - py;
		Theme.box(g, px, py, pw, ph, 0xF00D1021);
		Theme.frame(g, px, py, pw, ph, Theme.GOLD_LINE);
		g.fill(px + 1, py, px + pw - 1, py + 1, Theme.ORANGE);
		g.text(font, "ELEMENTY HUD", px + 6, py + 6, Theme.GOLD, false);
		List<Module> hud = Modules.ALL.stream().filter(Module::isHud).toList();
		String count = hud.stream().filter(Module::enabled).count() + "/" + hud.size();
		g.text(font, count, px + pw - 6 - font.width(count), py + 6, Theme.MUTED, false);
		int top = py + 18;
		int bottom = py + ph - 4;
		int rowH = 18;
		int content = hud.size() * rowH;
		panelScroll = Math.max(0, Math.min(panelScroll, Math.max(0, content - (bottom - top))));
		g.enableScissor(px + 1, top, px + pw - 1, bottom);
		for (int i = 0; i < hud.size(); i++) {
			Module m = hud.get(i);
			int y = top + i * rowH - (int) panelScroll;
			if (y + rowH < top || y > bottom) continue;
			boolean hover = mx >= px + 3 && mx < px + pw - 3 && my >= Math.max(y, top) && my < Math.min(y + rowH - 2, bottom);
			if (hover || m == selected) Theme.box(g, px + 3, y, pw - 6, rowH - 2, m == selected ? 0x26FF8A00 : 0x18FFFFFF);
			Icons.draw(g, m.id, px + 5, y, 1);
			g.text(font, Theme.fit(font, m.name, pw - 58), px + 24, y + 4, m.enabled() ? Theme.TEXT : Theme.MUTED, false);
			Theme.toggle(g, px + pw - 29, y + 3, m.enabled());
			int ry = Math.max(y, top);
			int rb = Math.min(y + rowH - 2, bottom);
			if (rb > ry) {
				hits.add(new Hit(px + 3, ry, pw - 6, rb - ry, () -> {
					m.setEnabled(!m.enabled());
					selected = m.enabled() ? m : null;
					TorchyConfig.get().save();
				}, "panel:" + m.id));
			}
		}
		g.disableScissor();
	}

	// ---- input ----

	/** For the in-game test: centre of a toolbar/panel element with this label. */
	public int @Nullable [] target(String label) {
		for (Hit h : hits) if (h.label.equals(label)) return new int[] {h.x + h.w / 2, h.y + h.h / 2};
		return null;
	}

	/** Keeps the element exactly where it is drawn now (it may have been moved out of another one's way). */
	private void pin(Module m, int[] b) {
		int mg = HudLayout.MARGIN;
		m.state().x = (float) (b[0] - mg) / Math.max(1, width - b[2] - 2 * mg);
		m.state().y = (float) (b[1] - mg) / Math.max(1, height - b[3] - 2 * mg);
		m.state().free = true;
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		boolean left = event.button() == InputConstants.MOUSE_BUTTON_LEFT;
		boolean right = event.button() == InputConstants.MOUSE_BUTTON_RIGHT;
		if (left) {
			for (int i = hits.size() - 1; i >= 0; i--) {
				if (hits.get(i).contains(event.x(), event.y())) {
					hits.get(i).action.run();
					return true;
				}
			}
		}
		if (overUi(event.x(), event.y())) return true;
		HudLayout.@Nullable Placed p = at(event.x(), event.y());
		if (p == null) {
			if (left) selected = null;
			return super.mouseClicked(event, doubleClick);
		}
		Module m = p.module();
		if (right) {
			m.setEnabled(false);
			if (selected == m) selected = null;
			TorchyConfig.get().save();
			return true;
		}
		if (!left) return false;
		selected = m;
		dragging = m;
		offX = event.x() - p.b()[0];
		offY = event.y() - p.b()[1];
		pin(m, p.b());
		return true;
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (dragging == null) return super.mouseDragged(event, dx, dy);
		int[] b = HudLayout.bounds(dragging, minecraft, width, height, preview(dragging));
		int m = HudLayout.MARGIN;
		int freeW = Math.max(1, width - b[2] - 2 * m);
		int freeH = Math.max(1, height - b[3] - 2 * m);
		double nx = Math.max(0, Math.min(freeW, event.x() - offX - m));
		double ny = Math.max(0, Math.min(freeH, event.y() - offY - m));
		guideX = -1;
		guideY = -1;
		if (snapping && !event.hasShiftDown()) {
			// Screen edges and centre.
			if (nx < SNAP) nx = 0;
			if (freeW - nx < SNAP) nx = freeW;
			if (Math.abs(nx - freeW / 2.0) < SNAP) {
				nx = freeW / 2.0;
				guideX = width / 2;
			}
			if (ny < SNAP) ny = 0;
			if (freeH - ny < SNAP) ny = freeH;
			if (Math.abs(ny - freeH / 2.0) < SNAP) {
				ny = freeH / 2.0;
				guideY = height / 2;
			}
			// Edges of the other elements: line up left/right/top/bottom sides or sit right next to them.
			double ax = nx + m;
			double ay = ny + m;
			for (HudLayout.Placed p : HudLayout.layout(minecraft, width, height, true, dragging)) {
				if (p.module() == dragging) continue;
				int[] o = p.b();
				// Our left edge to: their left, their right, just right of them; our right edge to: their right, their left, just left of them.
				double[] xs = {o[0], o[0] + o[2], o[0] + o[2] + 4, o[0] + o[2] - b[2], o[0] - b[2], o[0] - 4 - b[2]};
				double[] ys = {o[1], o[1] + o[3], o[1] + o[3] + 4, o[1] + o[3] - b[3], o[1] - b[3], o[1] - 4 - b[3]};
				for (int k = 0; k < xs.length && guideX < 0; k++) {
					if (Math.abs(ax - xs[k]) < SNAP) {
						ax = xs[k];
						guideX = (int) (k < 3 ? xs[k] : xs[k] + b[2] - 1);
					}
				}
				for (int k = 0; k < ys.length && guideY < 0; k++) {
					if (Math.abs(ay - ys[k]) < SNAP) {
						ay = ys[k];
						guideY = (int) (k < 3 ? ys[k] : ys[k] + b[3] - 1);
					}
				}
			}
			nx = Math.max(0, Math.min(freeW, ax - m));
			ny = Math.max(0, Math.min(freeH, ay - m));
		}
		dragging.state().x = (float) (nx / freeW);
		dragging.state().y = (float) (ny / freeH);
		return true;
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent event) {
		if (dragging != null) {
			dragging = null;
			guideX = -1;
			guideY = -1;
			TorchyConfig.get().save();
			return true;
		}
		return super.mouseReleased(event);
	}

	@Override
	public boolean mouseScrolled(double x, double y, double scrollX, double scrollY) {
		if (panelOpen && x < panelW() + 8 && y < toolbarY()) {
			panelScroll -= scrollY * 18;
			return true;
		}
		HudLayout.@Nullable Placed p = at(x, y);
		Module m = p != null ? p.module() : selected;
		if (m == null || scrollY == 0) return false;
		if (p != null) pin(m, p.b());
		resize(m, scrollY > 0 ? 0.1F : -0.1F);
		selected = m;
		return true;
	}

	private void resize(Module m, float delta) {
		float s = Math.round((m.state().hudScale + delta) * 10) / 10F;
		m.state().hudScale = Math.max(Module.MIN_HUD_SCALE, Math.min(Module.MAX_HUD_SCALE, s));
		scaleShownUntil = System.currentTimeMillis() + 1200;
		TorchyConfig.get().save();
	}

	private void nudge(Module m, int dx, int dy) {
		int[] b = HudLayout.bounds(m, minecraft, width, height, preview(m));
		b[0] = Math.max(HudLayout.MARGIN, Math.min(width - b[2] - HudLayout.MARGIN, b[0] + dx));
		b[1] = Math.max(HudLayout.MARGIN, Math.min(height - b[3] - HudLayout.MARGIN, b[1] + dy));
		pin(m, b);
		TorchyConfig.get().save();
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		int step = event.hasShiftDown() ? 10 : 1;
		if (selected != null) {
			switch (event.key()) {
				case InputConstants.KEY_LEFT -> nudge(selected, -step, 0);
				case InputConstants.KEY_RIGHT -> nudge(selected, step, 0);
				case InputConstants.KEY_UP -> nudge(selected, 0, -step);
				case InputConstants.KEY_DOWN -> nudge(selected, 0, step);
				case InputConstants.KEY_EQUALS, InputConstants.KEY_ADD -> resize(selected, 0.1F);
				case InputConstants.KEY_MINUS -> resize(selected, -0.1F);
				case InputConstants.KEY_DELETE -> {
					selected.setEnabled(false);
					selected = null;
					TorchyConfig.get().save();
				}
				case InputConstants.KEY_R -> {
					selected.resetPosition();
					TorchyConfig.get().save();
				}
				default -> {
					return super.keyPressed(event);
				}
			}
			return true;
		}
		if (event.key() == InputConstants.KEY_R) {
			for (Module m : Modules.ALL) m.resetPosition();
			TorchyConfig.get().save();
			return true;
		}
		return super.keyPressed(event);
	}
}
