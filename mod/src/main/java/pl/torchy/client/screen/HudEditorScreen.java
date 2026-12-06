package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Theme;
import pl.torchy.client.config.TorchyConfig;
import pl.torchy.client.hud.HudLayout;
import pl.torchy.client.hud.Module;
import pl.torchy.client.hud.Modules;

/** GUI Editor: drag HUD elements; they snap to the edges and the centre. */
public final class HudEditorScreen extends Screen {
	private static final int SNAP = 5;
	private final @Nullable Screen parent;
	private @Nullable Module dragging;
	private double offX;
	private double offY;
	private int guideX = -1;
	private int guideY = -1;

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

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		for (HudLayout.Placed p : HudLayout.layout(minecraft, width, height, true, dragging)) {
			Module m = p.module();
			int[] b = p.b();
			HudLayout.draw(g, minecraft, m, b, p.preview());
			boolean hover = m == dragging || (mouseX >= b[0] && mouseY >= b[1] && mouseX < b[0] + b[2] && mouseY < b[1] + b[3]);
			Theme.frame(g, b[0] - 2, b[1] - 2, b[2] + 4, b[3] + 4, hover ? Theme.GOLD : 0x66FFB800);
			if (hover) {
				int lw = font.width(m.name) + 6;
				int ly = b[1] > 14 ? b[1] - 13 : b[1] + b[3] + 3;
				Theme.box(g, b[0], ly, lw, 11, Theme.GOLD);
				g.text(font, m.name, b[0] + 3, ly + 2, 0xFF2A1404, false);
			}
		}
		if (guideX >= 0) g.fill(guideX, 0, guideX + 1, height, Theme.GOLD);
		if (guideY >= 0) g.fill(0, guideY, width, guideY + 1, Theme.GOLD);

		String tip = "GUI Editor — przeciągnij elementy  ·  R: domyślne położenie  ·  ESC: zapisz";
		int tw = font.width(tip) + 16;
		int tx = (width - tw) / 2;
		int ty = height - 58;
		Theme.box(g, tx, ty, tw, 16, 0xE00D1021);
		Theme.frame(g, tx, ty, tw, 16, Theme.GOLD_LINE);
		g.text(font, tip, tx + 8, ty + 4, Theme.TEXT, false);
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() != InputConstants.MOUSE_BUTTON_LEFT) return false;
		var placed = HudLayout.layout(minecraft, width, height, true, null);
		for (int i = placed.size() - 1; i >= 0; i--) {
			Module m = placed.get(i).module();
			int[] b = placed.get(i).b();
			if (event.x() >= b[0] && event.y() >= b[1] && event.x() < b[0] + b[2] && event.y() < b[1] + b[3]) {
				dragging = m;
				offX = event.x() - b[0];
				offY = event.y() - b[1];
				// Keep it where it is drawn now (it may have been moved out of another element's way).
				int mg = HudLayout.MARGIN;
				m.state().x = (float) (b[0] - mg) / Math.max(1, width - b[2] - 2 * mg);
				m.state().y = (float) (b[1] - mg) / Math.max(1, height - b[3] - 2 * mg);
				return true;
			}
		}
		return super.mouseClicked(event, doubleClick);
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
		// Snap: edges and centre.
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
	public boolean keyPressed(KeyEvent event) {
		if (event.key() == InputConstants.KEY_R) {
			for (Module m : Modules.ALL) m.resetPosition();
			TorchyConfig.get().save();
			return true;
		}
		return super.keyPressed(event);
	}
}
