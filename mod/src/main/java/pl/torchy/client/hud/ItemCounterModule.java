package pl.torchy.client.hud;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** How many arrows, pearls, totems, golden apples... you carry (own inventory only). */
public final class ItemCounterModule extends Module {
	private static final Item[][] GROUPS = {
		{Items.ARROW, Items.SPECTRAL_ARROW, Items.TIPPED_ARROW},
		{Items.ENDER_PEARL},
		{Items.TOTEM_OF_UNDYING},
		{Items.GOLDEN_APPLE, Items.ENCHANTED_GOLDEN_APPLE},
		{Items.WIND_CHARGE},
		{Items.FIREWORK_ROCKET},
	};
	private static final int[] SAMPLE = {64, 12, 2, 9, 0, 0};
	private static final int CELL = 30;
	private static final int H = 20;

	public ItemCounterModule() {
		super("items", "Item Counter", "Strzały, perły, totemy", "Liczy w Twoim ekwipunku strzały, perły Endu, totemy, złote jabłka, ładunki wiatru i fajerwerki. Pokazuje tylko to, co masz.", Category.PVP, null);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(false, 0.5F, 0.5F, 0.8F);
	}

	@Override
	public String sliderLabel() {
		return "Skala";
	}

	@Override
	public String sliderValue() {
		return Math.round(scale() * 100) + "%";
	}

	@Override
	public float scale() {
		return 0.5F + slider();
	}

	@Override
	public List<OptionRow> options() {
		return List.of(OptionRow.choice("zero", "Puste", 1, "Pokaż", "Ukryj"));
	}

	@Override
	public boolean isHud() {
		return true;
	}

	private record Entry(ItemStack icon, int count) {
	}

	private List<Entry> entries(Minecraft mc, boolean preview) {
		List<Entry> out = new ArrayList<>();
		boolean hideZero = option("zero", 1) == 1;
		for (int i = 0; i < GROUPS.length; i++) {
			int n;
			if (preview || mc.player == null) {
				n = SAMPLE[i];
			} else {
				n = 0;
				Inventory inv = mc.player.getInventory();
				for (int s = 0; s < inv.getContainerSize(); s++) {
					ItemStack st = inv.getItem(s);
					for (Item it : GROUPS[i]) if (st.is(it)) n += st.getCount();
				}
			}
			if (n == 0 && hideZero) continue;
			out.add(new Entry(new ItemStack(GROUPS[i][0]), n));
		}
		return out;
	}

	@Override
	public boolean hasContent(Minecraft mc) {
		return !entries(mc, false).isEmpty();
	}

	@Override
	public int width() {
		Minecraft mc = Minecraft.getInstance();
		return Math.max(1, entries(mc, mc.player == null).size()) * CELL + 4;
	}

	@Override
	public int width(Minecraft mc, boolean preview) {
		return Math.max(1, entries(mc, preview).size()) * CELL + 4;
	}

	@Override
	public int height() {
		return H;
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		List<Entry> list = entries(mc, preview);
		int w = Math.max(1, list.size()) * CELL + 4;
		Theme.panel(g, 0, 0, w, H);
		int x = 3;
		for (Entry e : list) {
			g.item(e.icon(), x, 2);
			String n = String.valueOf(e.count());
			g.text(font, n, x + 17, 7, e.count() == 0 ? Theme.RED : Theme.TEXT, true);
			x += CELL;
		}
	}
}
