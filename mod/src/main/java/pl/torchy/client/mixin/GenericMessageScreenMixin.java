package pl.torchy.client.mixin;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.FocusableTextWidget;
import net.minecraft.client.gui.screens.GenericMessageScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.screen.TorchyLoading;

/** One-line waiting screens ("Saving world", "Reading world data") in the Torchy style. */
@Mixin(GenericMessageScreen.class)
public abstract class GenericMessageScreenMixin extends Screen {
	@Shadow
	private @Nullable FocusableTextWidget textWidget;

	protected GenericMessageScreenMixin(Component title) {
		super(title);
	}

	@Inject(method = "init", at = @At("TAIL"))
	private void torchy$hideText(CallbackInfo ci) {
		// The card shows the message itself.
		if (TorchyLoading.themed() && textWidget != null) textWidget.visible = false;
	}

	@Inject(method = "extractBackground", at = @At("HEAD"), cancellable = true)
	private void torchy$draw(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		if (!TorchyLoading.themed()) return;
		TorchyLoading.draw(this, g, font, "Proszę czekać", title, null, -1, false);
		ci.cancel();
	}
}
