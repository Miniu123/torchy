package pl.torchy.client.hud;

import net.minecraft.SharedConstants;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.multiplayer.PlayerInfo;
import pl.torchy.client.Theme;
import pl.torchy.client.TorchyClient;
import pl.torchy.client.config.ModuleState;

/** "TORCHY CLIENT v2.0" with game version, FPS and ping. */
public final class InfoModule extends Module {
	public InfoModule() {
		super("info", "Torchy Info", "Wersja gry, FPS i ping", "Nagłówek Torchy Client z wersją gry, licznikiem FPS i pingiem do serwera.", Category.HUD, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.5F, 0, 0);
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

	private String title() {
		return "TORCHY CLIENT v" + TorchyClient.version();
	}

	public static String ping(Minecraft mc) {
		if (mc.getSingleplayerServer() != null) return "SP";
		if (mc.getConnection() == null || mc.player == null) return "—";
		PlayerInfo info = mc.getConnection().getPlayerInfo(mc.player.getUUID());
		return info == null ? "—" : info.getLatency() + "ms";
	}

	private String[] parts(Minecraft mc) {
		return new String[] {"Wersja: ", SharedConstants.getCurrentVersion().name(), "  |  FPS: ", String.valueOf(mc.getFps()), "  |  Ping: ", ping(mc)};
	}

	@Override
	public int width() {
		Minecraft mc = Minecraft.getInstance();
		Font font = mc.font;
		int line = 0;
		for (String s : parts(mc)) line += font.width(s);
		return Math.max(font.width(title()), line) + 26;
	}

	@Override
	public int height() {
		return 32;
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		int w = width();
		Theme.panel(g, 0, 0, w, 32);
		Theme.frame(g, 0, 0, w, 32, Theme.GOLD_LINE);
		Theme.torch(g, 5, 4, 1);
		g.text(font, title(), 21, 6, Theme.GOLD, true);
		int x = 21;
		String[] p = parts(mc);
		for (int i = 0; i < p.length; i++) {
			int color = i % 2 == 0 ? Theme.MUTED : (i == 1 ? Theme.TEXT : Theme.GREEN);
			g.text(font, p[i], x, 18, color, false);
			x += font.width(p[i]);
		}
	}
}
