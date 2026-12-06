package pl.torchy.client.hud;

import java.util.List;
import pl.torchy.client.config.ModuleState;

/** Visual only: smaller item in hand and lower fire overlay. */
public final class AnimationsModule extends Module {
	public AnimationsModule() {
		super("animations", "Physics & Animations", "Mniejsza broń, niski ogień", "Przedmiot w ręce rysowany mniejszy i płomienie przy podpaleniu niżej na ekranie. Tylko wygląd.", Category.OTHER, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.5F, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return "Przedmiot w ręce";
	}

	/** 50–100% of the normal size. */
	public float itemScale() {
		return 0.5F + slider() * 0.5F;
	}

	@Override
	public String sliderValue() {
		return Math.round(itemScale() * 100) + "%";
	}

	@Override
	public List<OptionRow> options() {
		return List.of(OptionRow.choice("lowfire", "Niski ogień", 0, "Wł.", "Wył."));
	}

	public boolean lowFire() {
		return enabled() && option("lowfire", 0) == 0;
	}
}
