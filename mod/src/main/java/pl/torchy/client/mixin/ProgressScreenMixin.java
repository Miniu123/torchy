package pl.torchy.client.mixin;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.ProgressScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.screen.TorchyLoading;

/** Progress screens (deleting a world, preparing data) in the Torchy style. */
@Mixin(ProgressScreen.class)
public abstract class ProgressScreenMixin extends Screen {
	@Shadow
	private @Nullable Component header;
	@Shadow
	private @Nullable Component stage;
	@Shadow
	private int progress;
	@Shadow
	private boolean stop;

	protected ProgressScreenMixin(Component title) {
		super(title);
	}

	@Inject(method = "extractRenderState", at = @At("HEAD"), cancellable = true)
	private void torchy$draw(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		// When stopped, the vanilla code closes the screen; leave that to it.
		if (stop || !TorchyLoading.themed()) return;
		TorchyLoading.draw(this, g, font, header != null ? header.getString() : "Proszę czekać", stage, null,
			progress > 0 ? progress / 100F : -1, false);
		ci.cancel();
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		if (stop || !TorchyLoading.themed()) super.extractBackground(g, mouseX, mouseY, a);
	}
}
