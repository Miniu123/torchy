package pl.torchy.client.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.hud.Modules;
import pl.torchy.client.screen.TorchyTitleScreen;

/** Shows the Torchy main menu instead of the vanilla title screen (Torchy Theme → Menu główne). */
@Mixin(Gui.class)
public abstract class GuiScreenMixin {
	@Shadow
	public abstract void setScreen(@Nullable Screen screen);

	@Inject(method = "setScreen", at = @At("HEAD"), cancellable = true)
	private void torchy$replaceTitle(@Nullable Screen screen, CallbackInfo ci) {
		boolean title = screen != null ? screen.getClass() == TitleScreen.class : Minecraft.getInstance().level == null;
		if (title && Modules.THEME.torchyTitle()) {
			ci.cancel();
			setScreen(new TorchyTitleScreen());
		}
	}
}
