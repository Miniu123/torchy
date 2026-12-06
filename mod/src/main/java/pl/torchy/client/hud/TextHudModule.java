package pl.torchy.client.hud;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;
import pl.torchy.client.config.ModuleState;

/** Small one-line HUD element: icon, label and a value (FPS, coordinates, clock...). */
public class TextHudModule extends Module {
	public interface Value {
		String get(TextHudModule self, Minecraft mc, boolean preview);
	}

	public interface Color {
		int get(TextHudModule self, Minecraft mc, String value);
	}

	public static final int H = 14;

	private final String label;
	private final Value value;
	private final Color color;
	private final float defX;
	private final float defY;
	private final List<OptionRow> extra;

	public TextHudModule(String id, String name, String description, String details, Category category, String label,
			float defX, float defY, Value value, Color color, OptionRow... extra) {
		super(id, name, description, details, category, null);
		this.label = label;
		this.value = value;
		this.color = color;
		this.defX = defX;
		this.defY = defY;
		this.extra = List.of(extra);
	}

	public TextHudModule(String id, String name, String description, String details, Category category, String label,
			float defX, float defY, Value value, OptionRow... extra) {
		this(id, name, description, details, category, label, defX, defY, value, (s, mc, v) -> Theme.TEXT, extra);
	}

	@Override
	protected ModuleState defaults() {
		return new ModuleState(false, 0.5F, defX, defY);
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
		List<OptionRow> out = new ArrayList<>(extra);
		out.add(OptionRow.choice("style", "Styl", 0, "Panel", "Sam tekst"));
		return out;
	}

	@Override
	public boolean isHud() {
		return true;
	}

	private String text(Minecraft mc, boolean preview) {
		return value.get(this, mc, preview || mc.player == null);
	}

	@Override
	public int width() {
		Minecraft mc = Minecraft.getInstance();
		Font font = mc.font;
		return 15 + font.width(label) + 5 + font.width(text(mc, false)) + 5;
	}

	@Override
	public int height() {
		return H;
	}

	@Override
	public void render(GuiGraphicsExtractor g, Minecraft mc, boolean preview) {
		Font font = mc.font;
		String v = text(mc, preview);
		int w = 15 + font.width(label) + 5 + font.width(v) + 5;
		boolean panel = option("style", 0) == 0;
		if (panel) {
			Theme.panel(g, 0, 0, w, H);
			g.fill(1, 3, 2, H - 3, Theme.GOLD);
		}
		Icons.drawSmall(g, id, 4, 3);
		g.text(font, label, 15, 3, Theme.MUTED, !panel);
		g.text(font, v, 15 + font.width(label) + 5, 3, color.get(this, mc, v), !panel);
	}
}
