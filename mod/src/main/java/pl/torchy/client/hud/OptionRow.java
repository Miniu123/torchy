package pl.torchy.client.hud;

import java.util.List;

/**
 * A row of small choices on a module card (e.g. minimap shape, crosshair colour).
 * {@code swatches} non-null means the values are colours drawn as squares.
 */
public record OptionRow(String key, String label, List<String> values, int[] swatches, int fallback) {
	public static OptionRow choice(String key, String label, int fallback, String... values) {
		return new OptionRow(key, label, List.of(values), null, fallback);
	}

	public static OptionRow colors(String key, String label, int fallback, int... colors) {
		return new OptionRow(key, label, List.of(), colors, fallback);
	}

	public int size() {
		return swatches != null ? swatches.length : values.size();
	}
}
