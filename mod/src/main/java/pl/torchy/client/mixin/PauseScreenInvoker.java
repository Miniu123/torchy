package pl.torchy.client.mixin;

import java.util.Optional;
import net.minecraft.core.Holder;
import net.minecraft.server.dialog.Dialog;
import net.minecraft.client.gui.screens.PauseScreen;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Invoker;

/** The server's extra pause-menu entries (server links, custom dialogs) for the Torchy pause menu. */
@Mixin(PauseScreen.class)
public interface PauseScreenInvoker {
	@Invoker("getCustomAdditions")
	Optional<? extends Holder<Dialog>> torchy$customAdditions();
}
