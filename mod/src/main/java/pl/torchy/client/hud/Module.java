package pl.torchy.client.hud;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import pl.torchy.client.config.ModuleState;
import pl.torchy.client.config.TorchyConfig;

/** One entry of the Torchy mods menu; HUD modules also draw on screen. */
public abstract class Module {
	public final String id;
	public final String name;
	public final String description;
	/** Longer text shown as a tooltip on the card. */
	public final String details;
	public final Category category;
	/** Shortcut shown on the card ("K"), or null. */
	public final String shortcut;

	protected Module(String id, String name, String description, String details, Category category, String shortcut) {
		this.id = id;
		this.name = name;
		this.description = description;
		this.details = details;
		this.category = category;
		this.shortcut = shortcut;
	}

	protected ModuleState defaults() {
		return new ModuleState(true, 0.5F, 0, 0);
	}

	public ModuleState state() {
		return TorchyConfig.get().module(id, this::defaults);
	}

	/** Puts the HUD element back where it starts. */
	public void resetPosition() {
		ModuleState d = defaults();
		state().x = d.x;
		state().y = d.y;
		state().hudScale = 1F;
		state().free = false;
	}

	public static final float MIN_HUD_SCALE = 0.5F;
	public static final float MAX_HUD_SCALE = 2.5F;

	/** Module scale times the size picked in the HUD editor. */
	public float hudScale() {
		float s = state().hudScale;
		if (!(s >= MIN_HUD_SCALE)) s = 1F;
		return scale() * Math.min(MAX_HUD_SCALE, s);
	}

	public boolean enabled() {
		return state().enabled;
	}

	public void setEnabled(boolean on) {
		if (state().enabled == on) return;
		state().enabled = on;
		onToggle(on);
	}

	/** Called when the module is switched on or off. */
	protected void onToggle(boolean on) {
	}

	/** Called when the slider is released or changed by keys. */
	public void onSliderChanged() {
	}

	public int option(String key, int fallback) {
		return state().option(key, fallback);
	}

	public void setOption(String key, int value) {
		state().options.put(key, value);
	}

	// ---- slider ----

	/** Slider caption, or null when the module has no slider. */
	public abstract String sliderLabel();

	public boolean hasSlider() {
		return sliderLabel() != null;
	}

	public abstract String sliderValue();

	public float slider() {
		return state().slider;
	}

	public void setSlider(float v) {
		state().slider = Math.max(0, Math.min(1, v));
	}

	public List<OptionRow> options() {
		return List.of();
	}

	// ---- HUD ----

	public boolean isHud() {
		return false;
	}

	public int width() {
		return 0;
	}

	public int height() {
		return 0;
	}

	/** Width for the given mode; modules whose width depends on content override this. */
	public int width(Minecraft mc, boolean preview) {
		return width();
	}

	/** Height for the given mode; modules whose height depends on content override this. */
	public int height(Minecraft mc, boolean preview) {
		return height();
	}

	public float scale() {
		return 1.0F;
	}

	/** Whether there is anything to show outside the editor (e.g. no effects → hidden). */
	public boolean hasContent(Minecraft mc) {
		return true;
	}

	/** Draws the module at 0,0 in its own coordinates. {@code preview} = HUD editor, show sample data. */
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
	}
}
