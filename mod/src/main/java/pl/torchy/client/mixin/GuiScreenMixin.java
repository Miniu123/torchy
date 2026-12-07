package pl.torchy.client.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.screens.PauseScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.hud.Modules;
import pl.torchy.client.screen.ContainerAnim;
import pl.torchy.client.screen.TorchyPauseScreen;
import pl.torchy.client.screen.TorchyServersScreen;
import pl.torchy.client.screen.TorchyTitleScreen;
import pl.torchy.client.screen.TorchyWorldsScreen;

/**
 * Shows the Torchy main menu instead of the vanilla title screen (Torchy Theme → Menu główne), the
 * Torchy server list instead of the vanilla one (Torchy Theme → Lista serwerów) and the Torchy worlds
 * list and pause menu (Torchy Theme → Inne ekrany).
 */
@Mixin(Gui.class)
public abstract class GuiScreenMixin {
	@Shadow
	public abstract void setScreen(@Nullable Screen screen);

	@Inject(method = "setScreen", at = @At("HEAD"), cancellable = true)
	private void torchy$replaceTitle(@Nullable Screen screen, CallbackInfo ci) {
		// Closing the inventory or a chest: play the closing animation first.
		if (ContainerAnim.interceptClose(screen)) {
			ci.cancel();
			return;
		}
		boolean title = screen != null ? screen.getClass() == TitleScreen.class : Minecraft.getInstance().level == null;
		if (title && Modules.THEME.torchyTitle()) {
			ci.cancel();
			setScreen(new TorchyTitleScreen());
			return;
		}
		if (screen != null && screen.getClass() == JoinMultiplayerScreen.class && Modules.THEME.torchyServers()) {
			if (TorchyServersScreen.openVanillaOnce) {
				TorchyServersScreen.openVanillaOnce = false;
				return;
			}
			ci.cancel();
			setScreen(new TorchyServersScreen(((JoinMultiplayerScreenAccessor) screen).torchy$lastScreen()));
			return;
		}
		if (screen == null || !Modules.THEME.torchyScreens()) return;
		if (screen.getClass() == SelectWorldScreen.class) {
			if (TorchyWorldsScreen.openVanillaOnce) {
				TorchyWorldsScreen.openVanillaOnce = false;
				return;
			}
			ci.cancel();
			setScreen(new TorchyWorldsScreen(((SelectWorldScreenAccessor) screen).torchy$lastScreen()));
		} else if (screen.getClass() == PauseScreen.class && ((PauseScreen) screen).showsPauseMenu()) {
			// F3+Esc (pause without the menu) keeps the vanilla screen.
			ci.cancel();
			setScreen(new TorchyPauseScreen());
		}
	}
}
