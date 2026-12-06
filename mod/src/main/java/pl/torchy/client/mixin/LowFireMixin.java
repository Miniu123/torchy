package pl.torchy.client.mixin;

import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.renderer.ScreenEffectRenderer;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import pl.torchy.client.hud.Modules;

/** "Niski ogień": the burning overlay sits lower so it covers less of the screen (visual). */
@Mixin(ScreenEffectRenderer.class)
abstract class LowFireMixin {
	@Unique
	private static boolean torchy$pushed;

	@Inject(method = "submitFire", at = @At("HEAD"))
	private static void torchy$lowerFire(PoseStack poseStack, SubmitNodeCollector collector, TextureAtlasSprite sprite, CallbackInfo ci) {
		torchy$pushed = Modules.ANIMATIONS.lowFire();
		if (torchy$pushed) {
			poseStack.pushPose();
			poseStack.translate(0.0F, -0.28F, 0.0F);
		}
	}

	@Inject(method = "submitFire", at = @At("RETURN"))
	private static void torchy$restore(PoseStack poseStack, SubmitNodeCollector collector, TextureAtlasSprite sprite, CallbackInfo ci) {
		if (torchy$pushed) {
			poseStack.popPose();
			torchy$pushed = false;
		}
	}
}
