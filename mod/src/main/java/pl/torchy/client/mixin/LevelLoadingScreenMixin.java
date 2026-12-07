package pl.torchy.client.mixin;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.LevelLoadingScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.multiplayer.LevelLoadTracker;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Util;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.screen.TorchyLoading;

/** Loading the world in the Torchy style; portal travel keeps the vanilla portal background. */
@Mixin(LevelLoadingScreen.class)
public abstract class LevelLoadingScreenMixin extends Screen {
	@Shadow
	private LevelLoadTracker loadTracker;
	@Shadow
	private float smoothedProgress;
	@Shadow
	private long lastNarration;
	@Shadow
	private LevelLoadingScreen.Reason reason;

	protected LevelLoadingScreenMixin(Component title) {
		super(title);
	}

	private boolean torchy$themed() {
		return TorchyLoading.themed() && reason == LevelLoadingScreen.Reason.OTHER;
	}

	@Inject(method = "extractRenderState", at = @At("HEAD"), cancellable = true)
	private void torchy$draw(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		if (!torchy$themed()) return;
		long now = Util.getMillis();
		if (now - lastNarration > 2000L) {
			lastNarration = now;
			triggerImmediateNarration(true);
		}
		boolean local = minecraft.hasSingleplayerServer();
		String title = local ? "Wczytywanie świata" : "Wchodzenie na serwer";
		String sub = local ? null : TorchyLoading.connectingTo;
		TorchyLoading.draw(this, g, font, title, Component.translatable("multiplayer.downloadingTerrain"), sub,
			loadTracker.hasProgress() ? smoothedProgress : -1, false);
		ci.cancel();
	}

	@Inject(method = "extractBackground", at = @At("HEAD"), cancellable = true)
	private void torchy$background(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		if (torchy$themed()) ci.cancel();
	}
}
