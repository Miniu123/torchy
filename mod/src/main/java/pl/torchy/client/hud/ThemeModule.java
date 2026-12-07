package pl.torchy.client.hud;

import java.util.List;
import pl.torchy.client.config.ModuleState;

/** Torchy Theme: how see-through the HUD panels and the menu are. */
public final class ThemeModule extends Module {
	public ThemeModule() {
		super("theme", "Torchy Theme", "Przezroczystość paneli", "Granat, pomarańcz i złoto. Suwak ustawia przezroczystość tła paneli HUD (0–90%), opcja Okno modów stosuje ją też do tego okna, Menu główne wybiera ekran startowy Torchy albo zwykły, Lista serwerów ekran serwerów Torchy albo zwykły, Inne ekrany wygląd Torchy dla listy światów, menu pauzy, dodawania serwera i ekranów łączenia oraz wczytywania, a Animacje okien włączają płynne otwieranie, zamykanie i przewijanie. Wyłączone = pełne tła.", Category.OTHER, null);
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
			OptionRow.choice("title", "Menu główne", 0, "Torchy", "Zwykłe"),
			OptionRow.choice("servers", "Lista serwerów", 0, "Torchy", "Zwykła"),
			OptionRow.choice("screens", "Inne ekrany", 0, "Torchy", "Zwykłe"),
			OptionRow.choice("anim", "Animacje okien", 0, "Włączone", "Wyłączone"));
	}

	/** Torchy main menu instead of the vanilla title screen (works even with the theme switched off). */
	public boolean torchyTitle() {
		return option("title", 0) == 0;
	}

	/** Torchy server list (Twoje serwery / Polecane) instead of the vanilla one. */
	public boolean torchyServers() {
		return option("servers", 0) == 0;
	}

	/** Torchy look for the worlds list, pause menu, server forms and the connecting/loading screens. */
	public boolean torchyScreens() {
		return option("screens", 0) == 0;
	}

	/** Opening/closing, hover and scrolling animations of the Torchy screens and the inventory. */
	public boolean animations() {
		return option("anim", 0) == 0;
	}

	public boolean transparentMenu() {
		return enabled() && option("menu", 0) == 0;
	}
}
