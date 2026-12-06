package pl.torchy.client.mixin;

import net.minecraft.client.Camera;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import pl.torchy.client.hud.Modules;

/** Zoom: narrows the field of view while the zoom key is held. */
@Mixin(Camera.class)
public abstract class CameraFovMixin {
	@Inject(method = "calculateFov", at = @At("RETURN"), cancellable = true)
	private void torchy$zoom(float partialTicks, CallbackInfoReturnable<Float> cir) {
		float d = Modules.ZOOM.divisor(partialTicks);
		if (d > 1.001F) cir.setReturnValue(cir.getReturnValueF() / d);
	}
}
