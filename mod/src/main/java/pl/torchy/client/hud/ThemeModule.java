package pl.torchy.client.hud;

import java.util.List;
import pl.torchy.client.config.ModuleState;

/** Torchy Theme: how see-through the HUD panels and the menu are. */
public final class ThemeModule extends Module {
	public ThemeModule() {
		super("theme", "Torchy Theme", "Przezroczystość paneli", "Granat, pomarańcz i złoto. Suwak ustawia przezroczystość tła paneli HUD (0–90%), opcja Okno modów stosuje ją też do tego okna, a Menu główne wybiera ekran startowy Torchy albo zwykły. Wyłączone = pełne tła.", Category.OTHER, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.6F, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return "Przezroczystość";
	}

	/** 0 = opaque panels, 0.9 = almost invisible; 0.1 when the theme is off (classic look). */
	public float transparency() {
		return enabled() ? slider() * 0.9F : 0.1F;
	}

	@Override
	public String sliderValue() {
		return Math.round(slider() * 90) + "%";
	}

	@Override
	public List<OptionRow> options() {
		return List.of(
			OptionRow.choice("menu", "Okno modów", 0, "Przezroczyste", "Pełne"),
			OptionRow.choice("title", "Menu główne", 0, "Torchy", "Zwykłe"));
	}

	/** Torchy main menu instead of the vanilla title screen (works even with the theme switched off). */
	public boolean torchyTitle() {
		return option("title", 0) == 0;
	}

	public boolean transparentMenu() {
		return enabled() && option("menu", 0) == 0;
	}
}
