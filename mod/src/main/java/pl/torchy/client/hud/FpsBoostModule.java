package pl.torchy.client.hud;

import java.util.Map;
import net.minecraft.client.CloudStatus;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Options;
import net.minecraft.server.level.ParticleStatus;
import pl.torchy.client.config.ModuleState;
import pl.torchy.client.config.TorchyConfig;

/**
 * Faster rendering through the game's own video options: no clouds, no entity
 * shadows, fewer particles and an FPS limit. The previous values are saved and
 * restored when the module is switched off.
 */
public final class FpsBoostModule extends Module {
	private static final int UNLIMITED = 260;

	public FpsBoostModule() {
		super("fpsboost", "FPS Boost", "Mniej efektów, limit FPS", "Wyłącza chmury i cienie bytów, ogranicza cząsteczki i ustawia limit FPS. Po wyłączeniu przywraca Twoje ustawienia.", Category.PERFORMANCE, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(false, 1.0F, 0, 0);
	}

	@Override
	public String sliderLabel() {
		return "Limit FPS";
	}

	private int limit() {
		return 30 + Math.round(slider() * 23) * 10;
	}

	@Override
	public String sliderValue() {
		return limit() >= UNLIMITED ? "bez limitu" : String.valueOf(limit());
	}

	@Override
	protected void onToggle(boolean on) {
		Options o = Minecraft.getInstance().options;
		Map<String, String> backup = TorchyConfig.get().fpsBackup;
		if (on) {
			if (backup.isEmpty()) {
				backup.put("clouds", o.cloudStatus().get().name());
				backup.put("shadows", String.valueOf(o.entityShadows().get()));
				backup.put("particles", o.particles().get().name());
				backup.put("fps", String.valueOf(o.framerateLimit().get()));
			}
			o.cloudStatus().set(CloudStatus.OFF);
			o.entityShadows().set(false);
			o.particles().set(ParticleStatus.DECREASED);
			o.framerateLimit().set(limit());
		} else if (!backup.isEmpty()) {
			try {
				o.cloudStatus().set(CloudStatus.valueOf(backup.getOrDefault("clouds", "FANCY")));
				o.entityShadows().set(Boolean.parseBoolean(backup.getOrDefault("shadows", "true")));
				o.particles().set(ParticleStatus.valueOf(backup.getOrDefault("particles", "ALL")));
				o.framerateLimit().set(Integer.parseInt(backup.getOrDefault("fps", "120")));
			} catch (IllegalArgumentException ignored) {
				// Unknown value in the file: keep what the game has now.
			}
			backup.clear();
		}
		o.save();
	}

	@Override
	public void onSliderChanged() {
		if (!enabled()) return;
		Options o = Minecraft.getInstance().options;
		o.framerateLimit().set(limit());
		o.save();
	}
}
