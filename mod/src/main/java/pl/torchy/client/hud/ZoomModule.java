package pl.torchy.client.hud;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.util.Mth;
import pl.torchy.client.config.ModuleState;

/** Hold the zoom key (C) to look closer, like a spyglass; the scroll wheel changes the zoom while held. */
public final class ZoomModule extends Module {
	private boolean held;
	private float extra = 1;
	private float current = 1;
	private float previous = 1;
	private boolean smoothBefore;
	private boolean cinematicOn;

	public ZoomModule() {
		super("zoom", "Zoom", "Przybliżenie pod klawiszem C", "Trzymaj C, żeby przybliżyć widok jak lunetą. Kółko myszy zmienia przybliżenie, puszczenie klawisza wraca do normalnego widoku.", Category.OTHER, "C");
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.25F, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return "Przybliżenie";
	}

	/** 2× to 10×. */
	private float base() {
		return 2 + slider() * 8;
	}

	@Override
	public String sliderValue() {
		return String.format(java.util.Locale.ROOT, "%.1f×", base());
	}

	@Override
	public List<OptionRow> options() {
		return List.of(
			OptionRow.choice("smooth", "Płynne", 0, "Wł.", "Wył."),
			OptionRow.choice("cinematic", "Kamera filmowa", 1, "Wł.", "Wył."));
	}

	public boolean active() {
		return held;
	}

	/** Called every client tick with the key state. */
	public void tick(Minecraft mc, boolean keyDown) {
		boolean now = enabled() && keyDown && mc.gui.screen() == null && mc.player != null;
		if (now && !held) {
			extra = 1;
			if (option("cinematic", 1) == 0) {
				smoothBefore = mc.options.smoothCamera;
				mc.options.smoothCamera = true;
				cinematicOn = true;
			}
		} else if (!now && held && cinematicOn) {
			mc.options.smoothCamera = smoothBefore;
			cinematicOn = false;
		}
		held = now;
		float target = held ? Mth.clamp(base() * extra, 1.5F, 30F) : 1;
		previous = current;
		current = option("smooth", 0) == 0 ? current + (target - current) * 0.45F : target;
		if (Math.abs(current - target) < 0.01F) current = target;
	}

	public void scroll(double amount) {
		extra = Mth.clamp(extra * (amount > 0 ? 1.15F : 1 / 1.15F), 0.4F, 3F);
	}

	/** FOV divisor for this frame. */
	public float divisor(float partialTicks) {
		return Mth.lerp(partialTicks, previous, current);
	}
}
