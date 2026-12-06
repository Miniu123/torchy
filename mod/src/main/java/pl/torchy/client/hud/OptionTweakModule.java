package pl.torchy.client.hud;

import java.util.Map;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Options;
import pl.torchy.client.config.ModuleState;
import pl.torchy.client.config.TorchyConfig;

/**
 * Switches one of the game's own options (Toggle Sprint, brightness, view
 * bobbing...). The previous value is saved and put back when the module is
 * switched off, so nothing here goes beyond what the options screen allows.
 */
public final class OptionTweakModule extends Module {
	public interface Tweak {
		/** Current value as text, saved before the module changes it. */
		String save(Options o);

		void apply(Options o, OptionTweakModule self);

		void restore(Options o, String saved);
	}

	private final Tweak tweak;
	private final boolean defaultOn;
	private final String sliderLabel;
	private final float sliderDefault;
	private final java.util.function.Function<Float, String> sliderText;

	public OptionTweakModule(String id, String name, String description, String details, Category category, boolean defaultOn, Tweak tweak) {
		this(id, name, description, details, category, defaultOn, tweak, null, 0, null);
	}

	public OptionTweakModule(String id, String name, String description, String details, Category category, boolean defaultOn, Tweak tweak,
			String sliderLabel, float sliderDefault, java.util.function.Function<Float, String> sliderText) {
		super(id, name, description, details, category, null);
		this.tweak = tweak;
		this.defaultOn = defaultOn;
		this.sliderLabel = sliderLabel;
		this.sliderDefault = sliderDefault;
		this.sliderText = sliderText;
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(defaultOn, sliderDefault, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return sliderLabel;
	}

	@Override
	public String sliderValue() {
		return sliderText == null ? "" : sliderText.apply(slider());
	}

	@Override
	protected void onToggle(boolean on) {
		Options o = Minecraft.getInstance().options;
		Map<String, String> backup = TorchyConfig.get().optionBackup;
		if (on) {
			backup.putIfAbsent(id, tweak.save(o));
			tweak.apply(o, this);
		} else {
			String saved = backup.remove(id);
			if (saved != null) {
				try {
					tweak.restore(o, saved);
				} catch (RuntimeException ignored) {
					// Unreadable backup: leave the option as it is.
				}
			}
		}
		o.save();
	}

	@Override
	public void onSliderChanged() {
		if (enabled()) {
			Options o = Minecraft.getInstance().options;
			tweak.apply(o, this);
			o.save();
		}
	}
}
