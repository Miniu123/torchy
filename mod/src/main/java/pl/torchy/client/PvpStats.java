package pl.torchy.client;

import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;

/**
 * What the player can already see, counted for the HUD: own hits in a row,
 * distance of the last own hit, own speed and session time. Nothing about
 * other players is read beyond the entity the player just hit.
 */
public final class PvpStats {
	private static final long COMBO_TIMEOUT_MS = 3000;

	private static int combo;
	private static long lastHit;
	private static double reach = -1;
	private static long reachTime;
	private static double speed;
	private static double lastX = Double.NaN;
	private static double lastZ;
	private static int lastHurtTime;
	private static long sessionStart;
	private static boolean inWorld;

	private PvpStats() {
	}

	/** Called on the client when the player attacks an entity. */
	public static void onAttack(Player player, Entity target) {
		if (!(target instanceof LivingEntity)) return;
		Vec3 eye = player.getEyePosition();
		AABB box = target.getBoundingBox();
		double dx = Math.max(box.minX - eye.x, Math.max(0, eye.x - box.maxX));
		double dy = Math.max(box.minY - eye.y, Math.max(0, eye.y - box.maxY));
		double dz = Math.max(box.minZ - eye.z, Math.max(0, eye.z - box.maxZ));
		reach = Math.sqrt(dx * dx + dy * dy + dz * dz);
		long now = System.currentTimeMillis();
		reachTime = now;
		combo = now - lastHit > COMBO_TIMEOUT_MS ? 1 : combo + 1;
		lastHit = now;
	}

	public static void tick(Minecraft mc) {
		if (mc.player == null || mc.level == null) {
			inWorld = false;
			lastX = Double.NaN;
			combo = 0;
			return;
		}
		if (!inWorld) {
			inWorld = true;
			sessionStart = System.currentTimeMillis();
		}
		double x = mc.player.getX();
		double z = mc.player.getZ();
		if (!Double.isNaN(lastX)) {
			double now = Math.hypot(x - lastX, z - lastZ) * 20;
			speed = speed * 0.6 + now * 0.4;
		}
		lastX = x;
		lastZ = z;
		int hurt = mc.player.hurtTime;
		if (hurt > lastHurtTime) combo = 0;
		lastHurtTime = hurt;
		if (System.currentTimeMillis() - lastHit > COMBO_TIMEOUT_MS) combo = 0;
	}

	public static int combo() {
		return combo;
	}

	/** Distance of the last hit in blocks, or -1 if there was none in the last 5 s. */
	public static double reach() {
		return System.currentTimeMillis() - reachTime > 5000 ? -1 : reach;
	}

	/** Horizontal speed in blocks per second. */
	public static double speed() {
		return speed;
	}

	public static long sessionMillis() {
		return inWorld ? System.currentTimeMillis() - sessionStart : 0;
	}
}
