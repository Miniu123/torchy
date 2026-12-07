package pl.torchy.client.mixin;

import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.world.inventory.ContainerInput;
import net.minecraft.world.inventory.Slot;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
import pl.torchy.client.screen.ContainerAnim;

/** While a container screen plays its closing animation it is already closed: ignore all input. */
@Mixin(AbstractContainerScreen.class)
public abstract class ContainerScreenMixin {
	@Inject(method = "slotClicked(Lnet/minecraft/world/inventory/Slot;IILnet/minecraft/world/inventory/ContainerInput;)V", at = @At("HEAD"), cancellable = true)
	private void torchy$noSlotClicks(Slot slot, int slotId, int button, ContainerInput input, CallbackInfo ci) {
		if (ContainerAnim.isClosing(this)) ci.cancel();
	}

	@Inject(method = "mouseClicked", at = @At("HEAD"), cancellable = true)
	private void torchy$noClicks(MouseButtonEvent event, boolean doubleClick, CallbackInfoReturnable<Boolean> cir) {
		if (ContainerAnim.isClosing(this)) cir.setReturnValue(true);
	}

	@Inject(method = "mouseReleased", at = @At("HEAD"), cancellable = true)
	private void torchy$noRelease(MouseButtonEvent event, CallbackInfoReturnable<Boolean> cir) {
		if (ContainerAnim.isClosing(this)) cir.setReturnValue(true);
	}

	@Inject(method = "mouseDragged", at = @At("HEAD"), cancellable = true)
	private void torchy$noDrag(MouseButtonEvent event, double dx, double dy, CallbackInfoReturnable<Boolean> cir) {
		if (ContainerAnim.isClosing(this)) cir.setReturnValue(true);
	}

	@Inject(method = "keyPressed", at = @At("HEAD"), cancellable = true)
	private void torchy$noKeys(KeyEvent event, CallbackInfoReturnable<Boolean> cir) {
		if (ContainerAnim.isClosing(this)) cir.setReturnValue(true);
	}
}
