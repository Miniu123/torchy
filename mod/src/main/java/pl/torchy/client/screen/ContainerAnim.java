package pl.torchy.client.screen;

import java.util.Map;
import java.util.WeakHashMap;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;

/**
 * Quick open and close animation for the inventory and every other container screen: the window
 * grows from 90% and the dark background fades in; on closing it shrinks and fades out.
 * Closing really happens (container closed, packet sent) before the animation; the screen only stays
 * on for a moment afterwards, with every click blocked.
 */
public final class ContainerAnim {
	private static final float OPEN_MS = 140;
	private static final float CLOSE_MS = 110;
	private static final Map<Screen, Long> OPENED = new WeakHashMap<>();

	private static @Nullable Screen closing;
	private static long closingAt;
	private static boolean finishing;
	/** Set while the delayed close really removes the screen, so the close is not intercepted again. */
	private static boolean bypass;

	private ContainerAnim() {
	}

	private static boolean animated(@Nullable Screen s) {
		return s instanceof AbstractContainerScreen<?> && Anim.enabled();
	}

	public static boolean isClosing(Object screen) {
		return closing != null && closing == screen;
	}

	private static float openVisibility(Screen s) {
		long now = System.currentTimeMillis();
		long o = OPENED.computeIfAbsent(s, k -> now);
		return Anim.clamp01((now - o) / OPEN_MS);
	}

	/** 0 = hidden, 1 = fully shown. */
	private static float visibility(Screen s) {
		if (s == closing) return 1 - Anim.clamp01((System.currentTimeMillis() - closingAt) / CLOSE_MS);
		return openVisibility(s);
	}

	/**
	 * Called by {@code Gui.setScreen}: returns true when the close was turned into an animation
	 * (the caller then cancels it for now).
	 */
	public static boolean interceptClose(@Nullable Screen next) {
		if (bypass) return false;
		Minecraft mc = Minecraft.getInstance();
		Screen current = mc.gui.screen();
		if (next != null) {
			// Another screen takes over: no animation, show it at once.
			closing = null;
			return false;
		}
		if (!animated(current) || mc.player == null || !mc.player.isAlive()) return false;
		if (closing == current) return true;
		// Closing while still opening: start from where the opening got to.
		float v = openVisibility(current);
		closing = current;
		closingAt = System.currentTimeMillis() - (long) ((1 - v) * CLOSE_MS);
		finishing = false;
		return true;
	}

	/** Really closes the screen once the animation is over (also called every tick as a fallback). */
	public static void tick(Minecraft mc) {
		if (closing != null && System.currentTimeMillis() - closingAt >= CLOSE_MS + 120) finish(mc);
	}

	private static void finish(Minecraft mc) {
		if (finishing || closing == null) return;
		finishing = true;
		Screen target = closing;
		mc.execute(() -> {
			if (closing == target && mc.gui.screen() == target) {
				bypass = true;
				try {
					mc.gui.setScreen(null);
				} finally {
					bypass = false;
				}
			}
			if (closing == target) closing = null;
			finishing = false;
		});
	}

	/** Starts the transform for this frame; returns true when it pushed a matrix (pop it after drawing). */
	public static boolean begin(Screen s, GuiGraphicsExtractor g) {
		if (!animated(s) && s != closing) return false;
		if (s == closing && System.currentTimeMillis() - closingAt >= CLOSE_MS) finish(Minecraft.getInstance());
		float v = visibility(s);
		if (v >= 1) return false;
		float e = s == closing ? v * v : Anim.easeOut(v);
		float scale = s == closing ? 0.85F + 0.15F * e : 0.9F + 0.1F * e;
		float cx = s.width / 2F;
		float cy = s.height / 2F;
		g.pose().pushMatrix();
		g.pose().translate(cx, cy + (1 - e) * 10);
		g.pose().scale(scale, scale);
		g.pose().translate(-cx, -cy);
		return true;
	}

	/** The dark background behind the window, drawn unscaled and fading with the animation. */
	public static void overlay(Screen s, GuiGraphicsExtractor g) {
		float v = visibility(s);
		g.pose().pushMatrix();
		g.pose().identity();
		int top = Math.round(0xC0 * v);
		int bottom = Math.round(0xD0 * v);
		g.fillGradient(0, 0, s.width, s.height, top << 24 | 0x101010, bottom << 24 | 0x101010);
		g.pose().popMatrix();
	}
}
