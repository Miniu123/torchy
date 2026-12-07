package pl.torchy.client.config;

import java.util.HashMap;
import java.util.Map;

/** Saved state of one module: on/off, its slider, HUD position and small options. */
public final class ModuleState {
	public boolean enabled = true;
	/** Slider position 0..1 (what it means depends on the module). */
	public float slider = 0.5F;
	/** HUD anchor: 0 = left/top edge, 1 = right/bottom edge of the free space. */
	public float x;
	public float y;
	/** Extra size set in the HUD editor (mouse wheel), on top of the module's own scale. */
	public float hudScale = 1F;
	/** Placed by hand in the editor: stays exactly there instead of moving out of other elements' way. */
	public boolean free;
	public Map<String, Integer> options = new HashMap<>();

	public ModuleState() {
	}

	public ModuleState(boolean enabled, float slider, float x, float y) {
		this.enabled = enabled;
		this.slider = slider;
		this.x = x;
		this.y = y;
	}

	public int option(String key, int fallback) {
		return options.getOrDefault(key, fallback);
	}
}
