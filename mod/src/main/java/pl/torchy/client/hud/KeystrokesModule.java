package pl.torchy.client.hud;

import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import pl.torchy.client.Cps;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** W/A/S/D, mouse buttons with CPS and the space bar. */
public final class KeystrokesModule extends Module {
	private static final int K = 20;
	private static final int GAP = 2;

	public KeystrokesModule() {
		super("keystrokes", "Keystrokes", "Klawisze i licznik CPS", "Pokazuje wciśnięte W, A, S, D, spację i przyciski myszy z liczbą kliknięć na sekundę. Skrót K włącza i wyłącza.", Category.PVP, "K");
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.5F, 1, 0.55F);
	}

	@Override
	public String sliderLabel() {
		return "Skala";
	}

	@Override
	public String sliderValue() {
		return Math.round(scale() * 100) + "%";
	}

	@Override
	public float scale() {
		return 0.5F + slider();
	}

	@Override
	public boolean isHud() {
		return true;
	}

	@Override
	public int width() {
		return 3 * K + 2 * GAP;
	}

	@Override
	public int height() {
		return 3 * K + 3 * GAP + 8;
	}

	private static void key(GuiGraphicsExtractor g, Font font, int x, int y, int w, int h, String label, String small, boolean down) {
		Theme.box(g, x, y, w, h, down ? 0x66FFB800 : Theme.keyColor());
		Theme.frame(g, x, y, w, h, down ? Theme.GOLD : 0x30FFFFFF);
		if (small == null) {
			g.centeredText(font, label, x + w / 2, y + (h - 8) / 2, 0xFFFFFFFF);
			return;
		}
		g.centeredText(font, label, x + w / 2, y + 3, 0xFFFFFFFF);
		g.pose().pushMatrix();
		g.pose().translate(x + w / 2.0F, y + 13);
		g.pose().scale(0.75F, 0.75F);
		g.centeredText(font, small, 0, 0, down ? 0xFFFFE2A6 : Theme.MUTED);
		g.pose().popMatrix();
	}

	private static boolean down(KeyMapping k, boolean preview, boolean sample) {
		return preview ? sample : k.isDown();
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		var o = mc.options;
		int y = 0;
		key(g, font, K + GAP, y, K, K, "W", null, down(o.keyUp, preview, true));
		y += K + GAP;
		key(g, font, 0, y, K, K, "A", null, down(o.keyLeft, preview, false));
		key(g, font, K + GAP, y, K, K, "S", null, down(o.keyDown, preview, false));
		key(g, font, 2 * (K + GAP), y, K, K, "D", null, down(o.keyRight, preview, true));
		y += K + GAP;
		int half = (width() - GAP) / 2;
		key(g, font, 0, y, half, K, "LMB", (preview ? 12 : Cps.left()) + " CPS", down(o.keyAttack, preview, true));
		key(g, font, half + GAP, y, width() - half - GAP, K, "RMB", (preview ? 8 : Cps.right()) + " CPS", down(o.keyUse, preview, false));
		y += K + GAP;
		boolean space = down(o.keyJump, preview, false);
		Theme.box(g, 0, y, width(), 8, space ? 0x66FFB800 : Theme.keyColor());
		Theme.frame(g, 0, y, width(), 8, space ? Theme.GOLD : 0x30FFFFFF);
		g.fill(width() / 4, y + 3, width() * 3 / 4, y + 5, 0xB0FFFFFF);
	}
}
