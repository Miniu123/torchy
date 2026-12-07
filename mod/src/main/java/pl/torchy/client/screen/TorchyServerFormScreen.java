package pl.torchy.client.screen;

import com.mojang.blaze3d.platform.InputConstants;
import it.unimi.dsi.fastutil.booleans.BooleanConsumer;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.FaviconTexture;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.ServerStatusPinger;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.client.resources.language.I18n;
import net.minecraft.network.chat.Component;
import net.minecraft.util.FormattedCharSequence;
import org.jspecify.annotations.Nullable;
import pl.torchy.client.Anim;
import pl.torchy.client.Icons;
import pl.torchy.client.Theme;

/**
 * Adding, editing and direct-connecting to a server in the Torchy style. Works like the game's own
 * screens (same fields, same validation, same callback) and adds a live preview of the typed address.
 */
public final class TorchyServerFormScreen extends Screen {
	public enum Mode { ADD, EDIT, DIRECT }

	private static final ServerData.ServerPackStatus[] PACKS = {
		ServerData.ServerPackStatus.PROMPT, ServerData.ServerPackStatus.ENABLED, ServerData.ServerPackStatus.DISABLED};
	private static final String[] PACK_LABELS = {"Pytaj", "Włączone", "Wyłączone"};

	private record Hit(int x, int y, int w, int h, Runnable action, String label) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	private final Screen parent;
	private final Mode mode;
	private final ServerData data;
	private final BooleanConsumer callback;
	private final List<Hit> hits = new ArrayList<>();
	private final Anim.Hover hover = new Anim.Hover();
	private final ServerStatusPinger pinger = new ServerStatusPinger();
	private final Map<ServerData, FaviconTexture> icons = new HashMap<>();
	private final Map<ServerData, byte[]> iconBytes = new HashMap<>();
	private @Nullable EditBox nameEdit;
	private @Nullable EditBox ipEdit;
	private ServerData.ServerPackStatus pack;
	private long opened;
	private @Nullable ServerData preview;
	private String typedIp = "";
	private long typedAt;
	private @Nullable Component tooltip;

	// Layout, set in init.
	private int x0;
	private int y0;
	private int w;
	private int h;

	public TorchyServerFormScreen(Screen parent, Mode mode, ServerData data, BooleanConsumer callback) {
		super(Component.translatable(mode == Mode.ADD ? "manageServer.add.title" : mode == Mode.EDIT ? "manageServer.edit.title" : "selectServer.direct"));
		this.parent = parent;
		this.mode = mode;
		this.data = data;
		this.callback = callback;
		this.pack = data.getResourcePackStatus();
	}

	private boolean direct() {
		return mode == Mode.DIRECT;
	}

	@Override
	protected void init() {
		if (opened == 0) opened = System.currentTimeMillis();
		w = Math.min(width - 16, 340);
		h = 36 + (direct() ? 0 : 36) + 36 + (direct() ? 0 : 32) + 50 + 30;
		x0 = (width - w) / 2;
		y0 = Math.max(4, (height - h) / 2);
		int fx = x0 + 12;
		int fw = w - 24;
		int y = y0 + 36;
		EditBox oldName = nameEdit;
		EditBox oldIp = ipEdit;
		if (!direct()) {
			// Borderless boxes draw the text at their top edge: put them on the field's text line.
			nameEdit = new EditBox(font, fx + 6, y + 18, fw - 12, 10, oldName, Component.translatable("manageServer.enterName"));
			if (oldName == null) nameEdit.setValue(data.name);
			nameEdit.setHint(Component.translatable("selectServer.defaultName"));
			styleBox(nameEdit);
			addWidget(nameEdit);
			y += 36;
		}
		ipEdit = new EditBox(font, fx + 6, y + 18, fw - 12, 10, oldIp, Component.translatable("manageServer.enterIp"));
		ipEdit.setMaxLength(128);
		if (oldIp == null) ipEdit.setValue(direct() ? minecraft.options.lastMpIp : data.ip);
		ipEdit.setHint(Component.literal("np. mc.hypixel.net").withColor(0x6F7593));
		styleBox(ipEdit);
		addWidget(ipEdit);
	}

	private void styleBox(EditBox box) {
		box.setBordered(false);
		box.setTextColor(Theme.TEXT);
		box.setTextShadow(false);
	}

	@Override
	protected void setInitialFocus() {
		setInitialFocus(nameEdit != null ? nameEdit : ipEdit);
	}

	@Override
	public void resize(int width, int height) {
		String name = nameEdit != null ? nameEdit.getValue() : "";
		String ip = ipEdit != null ? ipEdit.getValue() : "";
		init(width, height);
		if (nameEdit != null) nameEdit.setValue(name);
		if (ipEdit != null) ipEdit.setValue(ip);
	}

	@Override
	public void tick() {
		pinger.tick();
		// Preview: ping the address once it stops changing for a moment.
		String ip = ipEdit == null ? "" : ipEdit.getValue().trim();
		if (!ip.equals(typedIp)) {
			typedIp = ip;
			typedAt = System.currentTimeMillis();
			clearPreview();
		} else if (preview == null && valid() && System.currentTimeMillis() - typedAt > 650) {
			preview = new ServerData(ip, ip, ServerData.Type.OTHER);
			TorchyServersScreen.startPing(minecraft, pinger, preview, () -> {
			});
		}
	}

	private void clearPreview() {
		pinger.removeAll();
		if (preview != null) {
			FaviconTexture t = icons.remove(preview);
			if (t != null) t.close();
			iconBytes.remove(preview);
		}
		preview = null;
	}

	@Override
	public void removed() {
		clearPreview();
		if (direct() && ipEdit != null) {
			minecraft.options.lastMpIp = ipEdit.getValue();
			minecraft.options.save();
		}
	}

	@Override
	public void onClose() {
		callback.accept(false);
	}

	private boolean valid() {
		return ipEdit != null && ServerAddress.isValidAddress(ipEdit.getValue());
	}

	private void confirm() {
		if (!valid() || ipEdit == null) return;
		if (!direct() && nameEdit != null) {
			String name = nameEdit.getValue();
			data.name = name.isEmpty() ? I18n.get("selectServer.defaultName") : name;
			data.setResourcePackStatus(pack);
		}
		data.ip = ipEdit.getValue();
		callback.accept(true);
	}

	// ---- drawing ----

	@Override
	public void extractBackground(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		TorchyTitleScreen.drawScene(g, width, height);
		g.fill(0, 0, width, height, 0x66060712);
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float a) {
		hits.clear();
		tooltip = null;
		hover.frame();
		Anim.beginOpen(g, opened, x0 + w / 2, y0 + h / 2, 0);
		Theme.box(g, x0, y0, w, h, 0xF213182E);
		Theme.frame(g, x0, y0, w, h, 0x40FFB800);
		Theme.topEdge(g, x0, y0, w);

		// Header.
		Theme.box(g, x0 + 10, y0 + 8, 20, 20, 0xFF1A1E36);
		Icons.draw(g, direct() ? "zoom" : "server", x0 + 12, y0 + 10, 1);
		String head = mode == Mode.ADD ? "DODAJ SERWER" : mode == Mode.EDIT ? "EDYTUJ SERWER" : "POŁĄCZ BEZPOŚREDNIO";
		g.text(font, head, x0 + 36, y0 + 9, 0xFFF4EFE6, true);
		g.text(font, direct() ? "Wejdź bez zapisywania na liście" : "Zapisane w Twoich serwerach", x0 + 36, y0 + 19, Theme.MUTED, false);
		closeButton(g, mouseX, mouseY);
		g.fill(x0 + 1, y0 + 31, x0 + w - 1, y0 + 32, 0x14FFFFFF);

		int fx = x0 + 12;
		int fw = w - 24;
		int y = y0 + 36;
		if (nameEdit != null) {
			field(g, "Nazwa serwera", nameEdit, fx, y, fw, mouseX, mouseY, a, null);
			y += 36;
		}
		String err = ipEdit != null && !ipEdit.getValue().isEmpty() && !valid() ? "Nieprawidłowy adres" : null;
		if (ipEdit != null) field(g, "Adres serwera", ipEdit, fx, y, fw, mouseX, mouseY, a, err);
		y += 36;
		if (!direct()) {
			packRow(g, fx, y, fw, mouseX, mouseY);
			y += 32;
		}
		previewCard(g, fx, y, fw, mouseX, mouseY);
		footer(g, mouseX, mouseY);
		Anim.fadeCover(g, opened, x0, y0, w, h, 0x13182E, 0);
		Anim.endOpen(g);
		if (tooltip != null) g.setTooltipForNextFrame(font, font.split(tooltip, 220), mouseX, mouseY);
	}

	private void closeButton(GuiGraphicsExtractor g, int mx, int my) {
		int bx = x0 + w - 22;
		boolean over = mx >= bx && my >= y0 + 8 && mx < bx + 14 && my < y0 + 22;
		float hv = hover.get("close", over);
		Theme.box(g, bx, y0 + 8, 14, 14, Anim.mix(0x14FFFFFF, 0x55E8394D, hv));
		Theme.frame(g, bx, y0 + 8, 14, 14, Anim.mix(0x40FFFFFF, 0xAAE8394D, hv));
		g.centeredText(font, "×", bx + 7, y0 + 11, Theme.TEXT);
		hits.add(new Hit(bx, y0 + 8, 14, 14, this::onClose, "close"));
	}

	private void field(GuiGraphicsExtractor g, String label, EditBox box, int x, int y, int fw, int mx, int my, float a, @Nullable String error) {
		g.text(font, label, x + 1, y + 1, 0xFFC9C3B6, false);
		if (error != null) g.text(font, error, x + fw - font.width(error), y + 1, 0xFFFF6170, false);
		boolean focused = box.isFocused();
		boolean over = mx >= x && my >= y + 11 && mx < x + fw && my < y + 33;
		float f = hover.get("field:" + label, focused);
		float hv = hover.get("fieldhover:" + label, over);
		Theme.box(g, x, y + 11, fw, 22, Anim.mix(0xCC0A0D1C, 0xE60A0D1C, f));
		int frame = error != null ? 0xAAE8394D : Anim.mix(Anim.mix(0x22FFFFFF, 0x40FFFFFF, hv), Theme.GOLD, f);
		Theme.frame(g, x, y + 11, fw, 22, frame);
		// Focus underline grows from the middle.
		int half = Math.round((fw / 2F - 1) * f);
		if (half > 0) g.fill(x + fw / 2 - half, y + 32, x + fw / 2 + half, y + 33, Theme.ORANGE);
		box.extractRenderState(g, mx, my, a);
		// The whole field focuses the text box, not only its text line.
		hits.add(new Hit(x, y + 11, fw, 22, () -> {
			setFocused(box);
			box.moveCursorToEnd(false);
		}, "field:" + label));
	}

	private void packRow(GuiGraphicsExtractor g, int x, int y, int fw, int mx, int my) {
		g.text(font, "Paczki zasobów serwera", x + 1, y + 1, 0xFFC9C3B6, false);
		int segW = (fw - 4) / 3;
		int sel = 0;
		for (int i = 0; i < PACKS.length; i++) if (PACKS[i] == pack) sel = i;
		int sy = y + 12;
		Theme.box(g, x, sy, fw, 16, 0xCC0A0D1C);
		Theme.frame(g, x, sy, fw, 16, 0x22FFFFFF);
		// The orange marker slides to the chosen option.
		float mxPos = hover.follow("pack", x + 2 + sel * segW);
		Theme.box(g, Math.round(mxPos), sy + 2, segW, 12, Theme.ORANGE);
		g.fill(Math.round(mxPos) + 1, sy + 3, Math.round(mxPos) + segW - 1, sy + 8, Theme.GOLD);
		for (int i = 0; i < PACKS.length; i++) {
			int sx = x + 2 + i * segW;
			boolean over = mx >= sx && my >= sy && mx < sx + segW && my < sy + 16;
			boolean on = i == sel;
			float hv = hover.get("pack:" + i, over && !on);
			if (hv > 0 && !on) Theme.box(g, sx, sy + 2, segW, 12, Theme.withAlpha(0xFFFFFF, Math.round(0x1A * hv)));
			g.centeredText(font, PACK_LABELS[i], sx + segW / 2, sy + 4, on ? Theme.INK : Anim.mix(Theme.MUTED, Theme.TEXT, hv));
			ServerData.ServerPackStatus value = PACKS[i];
			hits.add(new Hit(sx, sy, segW, 16, () -> pack = value, "pack:" + i));
			if (over) tooltip = Component.literal(switch (i) {
				case 0 -> "Gra zapyta, gdy serwer zaproponuje paczkę zasobów.";
				case 1 -> "Paczki zasobów serwera wczytają się same.";
				default -> "Paczki zasobów serwera będą odrzucane.";
			});
		}
	}

	private void previewCard(GuiGraphicsExtractor g, int x, int y, int fw, int mx, int my) {
		int ch = 42;
		Theme.box(g, x, y, fw, ch, 0x10FFFFFF);
		Theme.frame(g, x, y, fw, ch, 0x14FFFFFF);
		g.text(font, "PODGLĄD", x + fw - 6 - font.width("PODGLĄD"), y + ch - 11, 0xFF4A5070, false);
		if (preview == null) {
			Theme.box(g, x + 5, y + 5, 32, 32, 0x60050610);
			Theme.frame(g, x + 4, y + 4, 34, 34, 0x22FFFFFF);
			String msg = ipEdit == null || ipEdit.getValue().isEmpty() ? "Wpisz adres, a pokażę podgląd serwera."
				: valid() ? "Sprawdzam serwer…" : "Ten adres nie wygląda poprawnie.";
			if (valid()) Theme.spinner(g, x + 21, y + 21);
			g.text(font, Theme.fit(font, msg, fw - 52), x + 44, y + 17, Theme.MUTED, false);
			return;
		}
		ServerData d = preview;
		FaviconTexture icon = TorchyServersScreen.updateIcon(minecraft, icons, iconBytes, d);
		Theme.box(g, x + 5, y + 5, 32, 32, 0xB0050610);
		g.blit(RenderPipelines.GUI_TEXTURED, icon.textureLocation(), x + 5, y + 5, 0, 0, 32, 32, 32, 32);
		Theme.frame(g, x + 4, y + 4, 34, 34, 0x40FFB800);
		int right = x + fw - 6;
		Component tip = TorchyServersScreen.drawPingBars(g, d, right - 13, y + 5, mx, my);
		if (tip != null) tooltip = tip;
		int sw = font.width(d.status);
		g.text(font, d.status, right - 19 - sw, y + 5, Theme.MUTED, false);
		String name = nameEdit != null && !nameEdit.getValue().isEmpty() ? nameEdit.getValue() : d.ip;
		g.text(font, Theme.fit(font, name, right - 25 - sw - (x + 44)), x + 44, y + 5, 0xFFFFFFFF, false);
		List<FormattedCharSequence> motd = font.split(d.motd, fw - 52 - font.width("PODGLĄD") - 4);
		for (int i = 0; i < Math.min(2, motd.size()); i++) g.text(font, motd.get(i), x + 44, y + 17 + i * 10, Theme.MUTED, false);
		if (motd.isEmpty() && d.state() == ServerData.State.PINGING) Theme.spinner(g, x + 50, y + 22);
	}

	private void footer(GuiGraphicsExtractor g, int mx, int my) {
		int y = y0 + h - 24;
		g.fill(x0 + 1, y - 5, x0 + w - 1, y - 4, 0x14FFFFFF);
		int bw = (w - 24 - 6) / 2;
		String ok = direct() ? "Dołącz" : mode == Mode.ADD ? "Dodaj serwer" : "Zapisz";
		button(g, ok, x0 + 12, y, bw, mx, my, valid(), Theme.ButtonStyle.PRIMARY, this::confirm, "done");
		button(g, "Anuluj", x0 + 12 + bw + 6, y, bw, mx, my, true, Theme.ButtonStyle.NORMAL, this::onClose, "cancel");
	}

	private void button(GuiGraphicsExtractor g, String label, int x, int y, int bw, int mx, int my, boolean active, Theme.ButtonStyle style, Runnable action, String id) {
		boolean over = active && mx >= x && my >= y && mx < x + bw && my < y + 18;
		Theme.button(g, font, label, x, y, bw, 18, style, active, hover.get(id, over));
		if (active) hits.add(new Hit(x, y, bw, 18, action, id));
	}

	// ---- input ----

	/** For the in-game test: centre of the element with this label, or null. */
	public int @Nullable [] target(String label) {
		for (Hit hit : hits) if (hit.label.equals(label)) return new int[] {hit.x + hit.w / 2, hit.y + hit.h / 2};
		return null;
	}

	/** For the in-game test: fills the fields as if typed. */
	public void fill(String name, String ip) {
		if (nameEdit != null) nameEdit.setValue(name);
		if (ipEdit != null) ipEdit.setValue(ip);
	}

	/** For the in-game test. */
	public boolean ipFocused() {
		return ipEdit != null && ipEdit.isFocused();
	}

	/** For the in-game test. */
	public ServerData.ServerPackStatus pack() {
		return pack;
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() == InputConstants.MOUSE_BUTTON_LEFT) {
			// Clicks on the text itself go to the text box (it places the cursor).
			for (EditBox box : new EditBox[] {nameEdit, ipEdit}) {
				if (box != null && box.isMouseOver(event.x(), event.y())) return super.mouseClicked(event, doubleClick);
			}
			for (int i = hits.size() - 1; i >= 0; i--) {
				Hit hit = hits.get(i);
				if (hit.contains(event.x(), event.y())) {
					hit.action.run();
					return true;
				}
			}
		}
		return super.mouseClicked(event, doubleClick);
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		if (event.isConfirmation() && valid()) {
			confirm();
			return true;
		}
		return super.keyPressed(event);
	}
}
