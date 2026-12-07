package pl.torchy.client.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.TransferState;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Util;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.screen.TorchyLoading;

/** "Connecting to the server" in the Torchy style (Torchy Theme → Inne ekrany). */
@Mixin(ConnectScreen.class)
public abstract class ConnectScreenMixin extends Screen {
	@Shadow
	private Component status;
	@Shadow
	private long lastNarration;

	protected ConnectScreenMixin(Component title) {
		super(title);
	}

	@Inject(method = "startConnecting", at = @At("HEAD"))
	private static void torchy$remember(Screen parent, Minecraft minecraft, ServerAddress address, ServerData data, boolean quickPlay,
		@Nullable TransferState transfer, CallbackInfo ci) {
		TorchyLoading.connectingTo = data.name.equals(data.ip) || data.name.isBlank() ? data.ip : data.name + "  ·  " + data.ip;
	}

	@Inject(method = "init", at = @At("TAIL"))
	private void torchy$placeButton(CallbackInfo ci) {
		if (TorchyLoading.themed()) TorchyLoading.placeButtons(this, true);
	}

	@Inject(method = "extractRenderState", at = @At("HEAD"), cancellable = true)
	private void torchy$draw(GuiGraphicsExtractor g, int mouseX, int mouseY, float a, CallbackInfo ci) {
		if (!TorchyLoading.themed()) return;
		long now = Util.getMillis();
		if (now - lastNarration > 2000L) {
			lastNarration = now;
			minecraft.getNarrator().saySystemNow(Component.translatable("narrator.joining"));
		}
		TorchyLoading.draw(this, g, font, "Łączenie", status, TorchyLoading.connectingTo, -1, true);
		TorchyLoading.dressWidgets(this, g, mouseX, mouseY, a, false);
		ci.cancel();
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		// The Torchy card draws its own scene; skip the panorama and blur under it.
		if (!TorchyLoading.themed()) super.extractBackground(g, mouseX, mouseY, a);
	}
}
