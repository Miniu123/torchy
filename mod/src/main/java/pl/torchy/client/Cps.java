package pl.torchy.client;

import com.mojang.blaze3d.platform.InputConstants;
import java.util.ArrayDeque;

/** Clicks per second for the left and right mouse button (last 1000 ms). */
public final class Cps {
	private static final ArrayDeque<Long> LEFT = new ArrayDeque<>();
	private static final ArrayDeque<Long> RIGHT = new ArrayDeque<>();

	private Cps() {
	}

	public static synchronized void click(int button) {
		long now = System.currentTimeMillis();
		// SDL numbering since 26.3: left = 1, right = 3.
		if (button == InputConstants.MOUSE_BUTTON_LEFT) LEFT.addLast(now);
		else if (button == InputConstants.MOUSE_BUTTON_RIGHT) RIGHT.addLast(now);
	}

	private static int count(ArrayDeque<Long> q) {
		long cutoff = System.currentTimeMillis() - 1000;
		while (!q.isEmpty() && q.peekFirst() < cutoff) q.pollFirst();
		return q.size();
	}

	public static synchronized int left() {
		return count(LEFT);
	}

	public static synchronized int right() {
		return count(RIGHT);
	}
}
