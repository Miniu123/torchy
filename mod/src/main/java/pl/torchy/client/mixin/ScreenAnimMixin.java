package pl.torchy.client.mixin;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.screen.ContainerAnim;

/** Wraps the drawing of container screens in the open/close animation of {@link ContainerAnim}. */
@Mixin(Screen.class)
public abstract class ScreenAnimMixin {
	@Unique
	private boolean torchy$animating;

	@Inject(method = "extractRenderStateWithTooltipAndSubtitles", at = @At("HEAD"))
	private void torchy$begin(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		torchy$animating = ContainerAnim.begin((Screen) (Object) this, g);
	}

	@Inject(method = "extractRenderStateWithTooltipAndSubtitles", at = @At("RETURN"))
	private void torchy$end(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		if (torchy$animating) {
			g.pose().popMatrix();
			torchy$animating = false;
		}
	}

	@Inject(method = "extractTransparentBackground", at = @At("HEAD"), cancellable = true)
	private void torchy$overlay(GuiGraphicsExtractor g, CallbackInfo ci) {
		if (torchy$animating) {
			ContainerAnim.overlay((Screen) (Object) this, g);
			ci.cancel();
		}
	}
}
