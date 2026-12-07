package pl.torchy.client.mixin;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.DisconnectedScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import org.spongepowered.asm.mixin.Mixin;
import pl.torchy.client.screen.TorchyLoading;

/** "Disconnected" / "Failed to connect" in the Torchy style; the vanilla widgets keep their jobs. */
@Mixin(DisconnectedScreen.class)
public abstract class DisconnectedScreenMixin extends Screen {
	protected DisconnectedScreenMixin(Component title) {
		super(title);
	}

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		if (TorchyLoading.themed()) TorchyLoading.drawDisconnected(this, g, font);
		else super.extractBackground(g, mouseX, mouseY, a);
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		if (TorchyLoading.themed()) TorchyLoading.dressWidgets(this, g, mouseX, mouseY, a, true);
		else super.extractRenderState(g, mouseX, mouseY, a);
	}
}
