package pl.torchy.client.hud;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.Hud;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.core.Holder;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** Active effects with time left; replaces the vanilla icons in the top-right corner. */
public final class PotionModule extends Module {
	private static final int W = 150;
	private static final int ROW = 22;
	private static final String[] ROMAN = {"", "", " II", " III", " IV", " V", " VI", " VII", " VIII", " IX", " X"};
	/** Longest duration seen per effect, for the progress bar. */
	private final Map<Holder<MobEffect>, Integer> longest = new HashMap<>();

	public PotionModule() {
		super("potions", "Potion Status", "Efekty i czas do końca", "Aktywne efekty z czasem i paskiem. Zastępuje ikonki efektów w prawym górnym rogu. Kończący się efekt miga.", Category.HUD, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.33F, 0, 0.66F);
	}

	@Override
	public String sliderLabel() {
		return "Ostrzeżenie";
	}

	private int warnSeconds() {
		return Math.round(slider() * 30);
	}

	@Override
	public String sliderValue() {
		return warnSeconds() == 0 ? "wył." : warnSeconds() + " s";
	}

	@Override
	public boolean isHud() {
		return true;
	}

	private static List<MobEffectInstance> sample() {
		return List.of(new MobEffectInstance(MobEffects.STRENGTH, 3300, 1), new MobEffectInstance(MobEffects.SPEED, 1440, 1),
			new MobEffectInstance(MobEffects.FIRE_RESISTANCE, 7800, 0));
	}

	private static List<MobEffectInstance> effects(Minecraft mc, boolean preview) {
		if (preview || mc.player == null) return sample();
		List<MobEffectInstance> out = new ArrayList<>();
		for (MobEffectInstance e : mc.player.getActiveEffects()) {
			if (e.showIcon()) out.add(e);
		}
		return out;
	}

	@Override
	public boolean hasContent(Minecraft mc) {
		return !effects(mc, false).isEmpty();
	}

	@Override
	public int width() {
		return W;
	}

	@Override
	public int height() {
		Minecraft mc = Minecraft.getInstance();
		return height(mc, mc.player == null);
	}

	@Override
	public int height(Minecraft mc, boolean preview) {
		return 17 + Math.max(1, effects(mc, preview).size()) * ROW + 2;
	}

	private static String time(MobEffectInstance e) {
		if (e.isInfiniteDuration()) return "∞";
		int s = e.getDuration() / 20;
		return s / 60 + ":" + String.format("%02d", s % 60);
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		List<MobEffectInstance> list = effects(mc, preview);
		int h = height(mc, preview);
		Theme.panel(g, 0, 0, W, h);
		int y = Theme.title(g, font, "POTION STATUS", 0, 0, W);
		boolean blinkOff = (System.currentTimeMillis() / 400) % 2 == 0;
		for (MobEffectInstance e : list) {
			Holder<MobEffect> effect = e.getEffect();
			int max = longest.merge(effect, e.getDuration(), Math::max);
			g.blitSprite(RenderPipelines.GUI_TEXTURED, Hud.getMobEffectSprite(effect), 4, y + 2, 18, 18);
			int amp = e.getAmplifier() + 1;
			String name = effect.value().getDisplayName().getString() + (amp < ROMAN.length ? ROMAN[amp] : " " + amp);
			String t = time(e);
			int tw = font.width(t);
			name = font.plainSubstrByWidth(name, W - 32 - tw - 6);
			g.text(font, name, 26, y + 3, Theme.TEXT, false);
			boolean ending = !e.isInfiniteDuration() && warnSeconds() > 0 && e.getDuration() / 20 < warnSeconds();
			g.text(font, t, W - 5 - tw, y + 3, ending && blinkOff ? Theme.RED : Theme.GOLD, false);
			g.fill(26, y + 15, W - 5, y + 17, 0x18FFFFFF);
			if (!e.isInfiniteDuration() && max > 0) {
				int bw = Math.round((W - 31) * Math.min(1, e.getDuration() / (float) max));
				g.fill(26, y + 15, 26 + bw, y + 17, ending ? Theme.RED : Theme.ORANGE);
			}
			y += ROW;
		}
		if (list.isEmpty()) g.text(font, "Brak efektów", 6, y + 5, Theme.MUTED, false);
	}
}
