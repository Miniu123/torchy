package pl.torchy.client.hud;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** Armour pieces and the held item with segmented durability bars. */
public final class ArmorModule extends Module {
	private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET, EquipmentSlot.MAINHAND};
	private static final int W = 150;
	private static final int ROW = 18;

	public ArmorModule() {
		super("armor", "Armor Status", "Wytrzymałość zbroi i broni", "Każda część zbroi i przedmiot w ręce z paskiem wytrzymałości. Poniżej progu ostrzeżenia (domyślnie 15%) pasek robi się czerwony.", Category.HUD, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(true, 0.22F, 0, 0.16F);
	}

	@Override
	public String sliderLabel() {
		return "Ostrzeżenie";
	}

	@Override
	public String sliderValue() {
		return Math.round(warn() * 100) + "%";
	}

	/** Durability fraction below which a bar turns red: 5–50%. */
	private float warn() {
		return 0.05F + slider() * 0.45F;
	}

	@Override
	public boolean isHud() {
		return true;
	}

	private static List<ItemStack> sample() {
		List<ItemStack> out = new ArrayList<>();
		int[] damage = {49, 80, 0, 183, 400};
		ItemStack[] items = {new ItemStack(Items.NETHERITE_HELMET), new ItemStack(Items.NETHERITE_CHESTPLATE), new ItemStack(Items.NETHERITE_LEGGINGS),
			new ItemStack(Items.NETHERITE_BOOTS), new ItemStack(Items.NETHERITE_SWORD)};
		for (int i = 0; i < items.length; i++) {
			items[i].setDamageValue(damage[i]);
			out.add(items[i]);
		}
		return out;
	}

	private static List<ItemStack> items(Minecraft mc, boolean preview) {
		if (preview || mc.player == null) return sample();
		List<ItemStack> out = new ArrayList<>();
		for (EquipmentSlot slot : SLOTS) {
			ItemStack s = mc.player.getItemBySlot(slot);
			if (s.isEmpty()) continue;
			if (slot == EquipmentSlot.MAINHAND && !s.isDamageableItem()) continue;
			out.add(s);
		}
		return out;
	}

	@Override
	public boolean hasContent(Minecraft mc) {
		return !items(mc, false).isEmpty();
	}

	@Override
	public int width() {
		return W;
	}

	@Override
	public int height() {
		Minecraft mc = Minecraft.getInstance();
		return 17 + Math.max(1, items(mc, mc.player == null).size()) * ROW + 3;
	}

	@Override
	public int height(Minecraft mc, boolean preview) {
		return 17 + Math.max(1, items(mc, preview).size()) * ROW + 3;
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		List<ItemStack> list = items(mc, preview);
		int h = height(mc, preview);
		Theme.panel(g, 0, 0, W, h);
		float warn = warn();
		int y = Theme.title(g, font, "ARMOR STATUS", 0, 0, W);
		for (ItemStack s : list) {
			g.item(s, 4, y + 1);
			if (s.isDamageableItem()) {
				int max = s.getMaxDamage();
				int left = max - s.getDamageValue();
				float frac = max == 0 ? 1 : left / (float) max;
				float segs = frac * 10;
				for (int i = 0; i < 10; i++) {
					int sx = 24 + i * 7;
					if (i + 1 <= segs) {
						int top = frac < warn ? Theme.RED : Theme.GOLD;
						int bottom = frac < warn ? 0xFFA3202F : Theme.ORANGE;
						g.fill(sx, y + 6, sx + 6, y + 9, top);
						g.fill(sx, y + 9, sx + 6, y + 12, bottom);
					} else if (i < segs) {
						g.fill(sx, y + 6, sx + 6, y + 12, 0x88FF9F1A);
					} else {
						g.fill(sx, y + 6, sx + 6, y + 12, 0x18FFFFFF);
					}
				}
				String num = String.valueOf(left);
				String tail = "/" + max;
				int tx = W - 4 - font.width(num + tail);
				g.text(font, num, tx, y + 5, frac < warn ? Theme.RED : Theme.TEXT, false);
				g.text(font, tail, tx + font.width(num), y + 5, Theme.MUTED, false);
			} else {
				g.text(font, "—", W - 4 - font.width("—"), y + 5, Theme.MUTED, false);
			}
			y += ROW;
		}
		if (list.isEmpty()) g.text(font, "Brak zbroi", 6, y + 5, Theme.MUTED, false);
	}
}
