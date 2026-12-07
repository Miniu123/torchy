package pl.torchy.client.hud;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import pl.torchy.client.screen.HudEditorScreen;
import pl.torchy.client.screen.TorchyMenuScreen;

/** Where HUD modules go on screen and drawing them. */
public final class HudLayout {
	public static final int MARGIN = 4;

	private HudLayout() {
	}

	/** {x, y, w, h} in GUI pixels. */
	public static int[] bounds(Module m, Minecraft mc, int screenW, int screenH, boolean preview) {
		float s = m.hudScale();
		int w = Math.round(m.width(mc, preview) * s);
		int h = Math.round(m.height(mc, preview) * s);
		int x = MARGIN + Math.round(m.state().x * Math.max(0, screenW - w - 2 * MARGIN));
		int y = MARGIN + Math.round(m.state().y * Math.max(0, screenH - h - 2 * MARGIN));
		return new int[] {x, y, w, h};
	}

	public static void draw(GuiGraphicsExtractor g, Minecraft mc, Module m, int[] b, boolean preview) {
		float s = m.hudScale();
		g.pose().pushMatrix();
		g.pose().translate(b[0], b[1]);
		g.pose().scale(s, s);
		m.render(g, mc, preview);
		g.pose().popMatrix();
	}

	/** Order in which elements claim their place; later ones move out of the way. */
	public static final List<Module> ORDER = Modules.HUD_ORDER;

	private static boolean overlaps(int[] a, int[] b) {
		return a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];
	}

	/**
	 * Bounds of all visible elements; one that would cover an earlier element is
	 * moved below it (if it still fits on screen). {@code fixed} and elements placed by hand are not moved.
	 */
	public static List<Placed> layout(Minecraft mc, int screenW, int screenH, boolean editor, Module fixed) {
		List<Placed> out = new ArrayList<>();
		for (Module m : ORDER) {
			if (!m.isHud() || !m.enabled()) continue;
			boolean preview = editor && !m.hasContent(mc);
			if (!editor && !m.hasContent(mc)) continue;
			int[] b = bounds(m, mc, screenW, screenH, preview);
			if (m != fixed && !m.state().free) {
				int[] moved = b.clone();
				boolean again = true;
				for (int guard = 0; again && guard < 8; guard++) {
					again = false;
					for (Placed p : out) {
						if (overlaps(moved, p.b)) {
							moved[1] = p.b[1] + p.b[3] + MARGIN;
							again = true;
						}
					}
				}
				if (moved[1] + moved[3] <= screenH - MARGIN) b = moved;
			}
			out.add(new Placed(m, b, preview));
		}
		return out;
	}

	public record Placed(Module module, int[] b, boolean preview) {
	}

	/** In-game HUD pass. */
	public static void renderAll(GuiGraphicsExtractor g, Minecraft mc) {
		if (mc.gui.screen() instanceof HudEditorScreen || mc.gui.screen() instanceof TorchyMenuScreen || mc.player == null) return;
		// Hidden with the rest of the HUD (F1) and while the F3 debug text would sit under the panels.
		if (mc.gui.hud.isHidden() || mc.getDebugOverlay().showDebugScreen()) return;
		for (Placed p : layout(mc, g.guiWidth(), g.guiHeight(), false, null)) {
			draw(g, mc, p.module(), p.b(), false);
		}
	}
}
