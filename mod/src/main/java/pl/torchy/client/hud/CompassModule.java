package pl.torchy.client.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.util.Mth;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** Compass strip at the top of the screen showing where you are facing. */
public final class CompassModule extends Module {
	private static final int W = 160;
	private static final int H = 18;
	private static final String[] NAMES = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};
	private static final String[] BEARINGS = {"N", "NE", "E", "SE", "S", "SW", "W", "NW"};

	public CompassModule() {
		super("compass", "Kompas", "Pasek kierunku u góry", "Pasek z kierunkami świata i stopniami, jak w grach z otwartym światem. Pokazuje tylko, gdzie patrzysz.", Category.HUD, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(false, 0.5F, 0.5F, 0);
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
		return W;
	}

	@Override
	public int height() {
		return H;
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		float yaw = preview || mc.player == null ? 20 : Mth.wrapDegrees(mc.player.getYRot());
		Theme.panel(g, 0, 0, W, H);
		g.enableScissor(1, 0, W - 1, H);
		// 0.9 px per degree, about 85 degrees each side.
		for (int deg = 0; deg < 360; deg += 15) {
			float rel = Mth.wrapDegrees(deg - yaw);
			int x = Math.round(W / 2F + rel * 0.9F);
			if (x < -10 || x > W + 10) continue;
			if (deg % 45 == 0) {
				String n = NAMES[Math.floorMod(deg / 45, 8)];
				if (Math.abs(x - W / 2) < 22) {
					g.fill(x, H - 5, x + 1, H - 2, 0x80FFFFFF);
					continue;
				}
				boolean main = n.length() == 1;
				g.centeredText(font, n, x, 2, main ? (n.equals("N") ? Theme.RED : Theme.TEXT) : Theme.MUTED);
				g.fill(x, H - 5, x + 1, H - 2, main ? Theme.GOLD : 0x80FFFFFF);
			} else {
				g.fill(x, H - 4, x + 1, H - 2, 0x40FFFFFF);
			}
		}
		g.disableScissor();
		// Heading in degrees above the centre marker.
		// The letter under the marker is hidden, so the box names the direction too: "W 255".
		int heading = Math.floorMod(Math.round(yaw) + 180, 360);
		String d = BEARINGS[Math.floorMod(Math.round(heading / 45F), 8)] + " " + heading;
		int dw = font.width(d) + 6;
		Theme.box(g, W / 2 - dw / 2, 1, dw, 11, Theme.ORANGE);
		g.fill(W / 2 - dw / 2 + 1, 2, W / 2 - dw / 2 + dw - 1, 6, Theme.GOLD);
		g.text(font, d, W / 2 - font.width(d) / 2, 3, 0xFF2A1404, false);
		g.fill(W / 2 - 1, 12, W / 2 + 2, H - 1, Theme.ORANGE);
	}
}
