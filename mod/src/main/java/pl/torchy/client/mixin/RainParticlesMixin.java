package pl.torchy.client.mixin;

import net.minecraft.client.multiplayer.ClientLevel;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.hud.Modules;

/** Czysta pogoda: also no rain splashes on the ground and no rain sound. */
@Mixin(ClientLevel.class)
public abstract class RainParticlesMixin {
	@Inject(method = "tickWeatherEffects", at = @At("HEAD"), cancellable = true)
	private void torchy$noSplashes(CallbackInfo ci) {
		if (Modules.CLEAR_WEATHER.enabled()) ci.cancel();
	}
}
