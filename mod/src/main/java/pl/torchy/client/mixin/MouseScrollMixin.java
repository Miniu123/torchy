package pl.torchy.client.mixin;

import net.minecraft.client.MouseHandler;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.hud.Modules;

/** While zooming, the scroll wheel changes the zoom instead of the hotbar slot. */
@Mixin(MouseHandler.class)
public abstract class MouseScrollMixin {
	@Inject(method = "onScroll", at = @At("HEAD"), cancellable = true)
	private void torchy$zoomScroll(long handle, double xoffset, double yoffset, CallbackInfo ci) {
		if (Modules.ZOOM.active() && yoffset != 0) {
			Modules.ZOOM.scroll(yoffset);
			ci.cancel();
		}
	}
}
