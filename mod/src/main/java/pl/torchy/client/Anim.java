package pl.torchy.client;

import java.util.HashMap;
import java.util.Map;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import pl.torchy.client.hud.Modules;

/** Small animation helpers for the Torchy screens: easing, open transitions and smooth hover. */
public final class Anim {
	private Anim() {
	}

	/** Torchy Theme → Animacje okien; when off, every animation jumps straight to its end. */
	public static boolean enabled() {
		return Modules.THEME.animations();
	}

	public static float clamp01(float t) {
		return t < 0 ? 0 : t > 1 ? 1 : t;
	}

	/** Fast start, soft stop. */
	public static float easeOut(float t) {
		t = clamp01(t);
		float u = 1 - t;
		return 1 - u * u * u;
	}

	/** Ease-out with a small overshoot (for pop-in effects). */
	public static float easeOutBack(float t) {
		t = clamp01(t);
		float c1 = 1.4F;
		float c3 = c1 + 1;
		float u = t - 1;
		return 1 + c3 * u * u * u + c1 * u * u;
	}

	/** 0..1 progress of an animation of {@code ms} that started at {@code start}, optionally delayed. */
	public static float progress(long start, float ms, float delayMs) {
		if (!enabled()) return 1;
		return clamp01((System.currentTimeMillis() - start - delayMs) / ms);
	}

	public static float progress(long start, float ms) {
		return progress(start, ms, 0);
	}

	public static int lerp(int a, int b, float t) {
		return Math.round(a + (b - a) * t);
	}

	/** Blends two ARGB colours channel by channel. */
	public static int mix(int a, int b, float t) {
		t = clamp01(t);
		int aa = a >>> 24;
		int ar = a >> 16 & 0xFF;
		int ag = a >> 8 & 0xFF;
		int ab = a & 0xFF;
		int ba = b >>> 24;
		int br = b >> 16 & 0xFF;
		int bg = b >> 8 & 0xFF;
		int bb = b & 0xFF;
		return lerp(aa, ba, t) << 24 | lerp(ar, br, t) << 16 | lerp(ag, bg, t) << 8 | lerp(ab, bb, t);
	}

	/**
	 * Starts the "panel opens" transform: the content grows from 94% and rises 12 px into place.
	 * Pair with {@link #endOpen}. Hit boxes stay in final coordinates (the animation is short).
	 */
	public static void beginOpen(GuiGraphicsExtractor g, long opened, int cx, int cy, float delayMs) {
		float e = easeOut(progress(opened, 280, delayMs));
		float s = 0.94F + 0.06F * e;
		g.pose().pushMatrix();
		g.pose().translate(cx, cy + (1 - e) * 12);
		g.pose().scale(s, s);
		g.pose().translate(-cx, -cy);
	}

	public static void endOpen(GuiGraphicsExtractor g) {
		g.pose().popMatrix();
	}

	/** Covers a freshly opened panel with its own background colour, fading out (content "appears"). */
	public static void fadeCover(GuiGraphicsExtractor g, long opened, int x, int y, int w, int h, int rgb, float delayMs) {
		float e = progress(opened, 260, delayMs);
		if (e >= 1) return;
		Theme.box(g, x, y, w, h, Theme.withAlpha(rgb, Math.round((1 - easeOut(e)) * 255)));
	}

	/** Smooth 0..1 hover amount per element key; call {@link #frame} once per frame first. */
	public static final class Hover {
		private final Map<String, Float> values = new HashMap<>();
		private long last = System.currentTimeMillis();
		private float dt;

		public void frame() {
			long now = System.currentTimeMillis();
			dt = Math.min(0.1F, (now - last) / 1000F);
			last = now;
		}

		/** Moves towards 1 while {@code on}, towards 0 otherwise (about 120 ms each way). */
		public float get(String key, boolean on) {
			if (!enabled()) return on ? 1 : 0;
			float v = values.getOrDefault(key, 0F);
			float step = dt / 0.12F;
			v = on ? Math.min(1, v + step) : Math.max(0, v - step);
			if (v == 0) values.remove(key);
			else values.put(key, v);
			return easeOut(v);
		}

		/** Smoothly follows a target number (for sliding indicators). */
		public float follow(String key, float target) {
			Float v = values.get(key);
			if (v == null || !enabled()) {
				values.put(key, target);
				return target;
			}
			float k = 1 - (float) Math.pow(0.0001, dt);
			float n = v + (target - v) * k;
			if (Math.abs(target - n) < 0.25F) n = target;
			values.put(key, n);
			return n;
		}

		/** Jumps a followed value straight to {@code value} (no animation). */
		public void set(String key, float value) {
			values.put(key, value);
		}

		/** Like {@link #follow}, with a time constant: {@code speed} is how much of the gap closes per second (0..1, e.g. 0.9999). */
		public float follow(String key, float target, double speed) {
			Float v = values.get(key);
			if (v == null || !enabled()) {
				values.put(key, target);
				return target;
			}
			float k = 1 - (float) Math.pow(1 - speed, dt);
			float n = v + (target - v) * k;
			if (Math.abs(target - n) < 0.2F) n = target;
			values.put(key, n);
			return n;
		}
	}
}
