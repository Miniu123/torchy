package pl.torchy.client.hud;

import java.time.LocalTime;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import net.minecraft.client.Minecraft;
import net.minecraft.util.Mth;
import pl.torchy.client.Cps;
import pl.torchy.client.PvpStats;
import pl.torchy.client.Theme;

/** All Torchy modules in menu order. */
public final class Modules {
	private static final String[] DIRS = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};

	// ---- HUD ----
	public static final InfoModule INFO = new InfoModule();
	public static final MinimapModule MINIMAP = new MinimapModule();
	public static final ArmorModule ARMOR = new ArmorModule();
	public static final PotionModule POTIONS = new PotionModule();
	public static final TextHudModule COORDS = new TextHudModule("coords", "Koordynaty", "X, Y, Z i kierunek",
		"Twoja pozycja i kierunek patrzenia (N, NE, E...). To samo co w F3, tylko czytelniej.", Category.HUD, "XYZ", 0, 0.42F,
		(self, mc, p) -> {
			String xyz = p ? "128, 64, -256" : mc.player.getBlockX() + ", " + mc.player.getBlockY() + ", " + mc.player.getBlockZ();
			if (self.option("dir", 0) != 0) return xyz;
			float yaw = p ? 180 : mc.player.getYRot();
			return xyz + "  " + DIRS[Math.floorMod(Math.round(yaw / 45F), 8)];
		}, OptionRow.choice("dir", "Kierunek", 0, "Wł.", "Wył."));
	public static final CompassModule COMPASS = new CompassModule();
	public static final TextHudModule CLOCK = new TextHudModule("clock", "Zegar", "Prawdziwa godzina",
		"Aktualna godzina z Twojego komputera, żeby nie przegapić, ile już grasz.", Category.HUD, "Godzina", 1, 0.36F,
		(self, mc, p) -> {
			LocalTime t = LocalTime.now();
			if (self.option("format", 0) == 0) return String.format(Locale.ROOT, "%02d:%02d", t.getHour(), t.getMinute());
			int h = t.getHour() % 12 == 0 ? 12 : t.getHour() % 12;
			return String.format(Locale.ROOT, "%d:%02d %s", h, t.getMinute(), t.getHour() < 12 ? "AM" : "PM");
		}, OptionRow.choice("format", "Format", 0, "24h", "12h"));
	public static final TextHudModule DAYTIME = new TextHudModule("daytime", "Czas w świecie", "Dzień i pora w grze",
		"Który to dzień w świecie i która godzina w grze (noc zaczyna się około 19:00).", Category.HUD, "Dzień", 1, 0.42F,
		(self, mc, p) -> {
			if (p || mc.level == null) return "12  ·  14:30";
			long t = mc.level.getOverworldClockTime();
			long day = t / 24000 + 1;
			long tod = Math.floorMod(t, 24000L);
			int hour = (int) ((tod / 1000 + 6) % 24);
			int min = (int) (tod % 1000 * 60 / 1000);
			return day + "  ·  " + String.format(Locale.ROOT, "%02d:%02d", hour, min);
		});
	public static final TextHudModule SERVER = new TextHudModule("server", "Serwer", "Adres i liczba graczy",
		"Adres serwera, na którym grasz, i ilu graczy jest online (w świecie lokalnym: „Świat lokalny”).", Category.HUD, "Serwer", 0.5F, 0.06F,
		(self, mc, p) -> {
			if (p) return "play.example.net  ·  128";
			String name = mc.getSingleplayerServer() != null ? "Świat lokalny" : mc.getCurrentServer() != null ? mc.getCurrentServer().ip : "—";
			int players = mc.getConnection() != null ? mc.getConnection().getOnlinePlayers().size() : 0;
			return name + "  ·  " + players;
		});

	// ---- PvP ----
	public static final KeystrokesModule KEYSTROKES = new KeystrokesModule();
	public static final CrosshairModule CROSSHAIR = new CrosshairModule();
	public static final TextHudModule CPS = new TextHudModule("cps", "CPS", "Kliknięcia na sekundę",
		"Liczba kliknięć lewym i prawym przyciskiem myszy w ostatniej sekundzie.", Category.PVP, "CPS", 1, 0.48F,
		(self, mc, p) -> p ? "8 | 3" : Cps.left() + " | " + Cps.right());
	public static final TextHudModule COMBO = new TextHudModule("combo", "Combo", "Trafienia z rzędu",
		"Ile razy z rzędu trafiłeś, zanim ktoś trafił Ciebie (zeruje się po 3 s bez trafienia).", Category.PVP, "Combo", 0.5F, 0.62F,
		(self, mc, p) -> String.valueOf(p ? 4 : PvpStats.combo()),
		(self, mc, v) -> v.length() > 1 || v.charAt(0) >= '3' ? Theme.GOLD : Theme.TEXT);
	public static final TextHudModule REACH = new TextHudModule("reach", "Reach Display", "Odległość ostatniego ciosu",
		"Z jakiej odległości trafiłeś ostatnio (od oczu do celu). Tylko informacja, zasięgu nie zmienia.", Category.PVP, "Zasięg", 0.5F, 0.68F,
		(self, mc, p) -> {
			double r = p ? 2.87 : PvpStats.reach();
			return r < 0 ? "—" : String.format(Locale.ROOT, "%.2f m", r);
		});
	public static final TextHudModule PING = new TextHudModule("ping", "Ping", "Opóźnienie do serwera",
		"Twój ping do serwera w milisekundach: zielony do 80, złoty do 150, dalej czerwony.", Category.PVP, "Ping", 1, 0.30F,
		(self, mc, p) -> p ? "42ms" : InfoModule.ping(mc),
		(self, mc, v) -> {
			if (!v.endsWith("ms")) return Theme.TEXT;
			int ms = Integer.parseInt(v.substring(0, v.length() - 2));
			return ms < 80 ? Theme.GREEN : ms < 150 ? Theme.GOLD : Theme.RED;
		});
	public static final TextHudModule SPEED = new TextHudModule("speed", "Prędkość", "Bloki na sekundę",
		"Twoja prędkość w poziomie: chodzenie ok. 4,3, sprint ok. 5,6 bloku na sekundę.", Category.PVP, "Prędkość", 0, 0.48F,
		(self, mc, p) -> String.format(Locale.ROOT, "%.1f b/s", p ? 5.6 : PvpStats.speed()));
	public static final ItemCounterModule ITEMS = new ItemCounterModule();
	public static final OptionTweakModule TOGGLE_SPRINT = new OptionTweakModule("togglesprint", "Toggle Sprint", "Sprint bez trzymania",
		"Włącza opcję gry „Bieg: przełączanie”: jedno wciśnięcie klawisza biegu włącza sprint, drugie wyłącza.", Category.PVP, false,
		new OptionTweakModule.Tweak() {
			public String save(net.minecraft.client.Options o) {
				return String.valueOf(o.toggleSprint().get());
			}

			public void apply(net.minecraft.client.Options o, OptionTweakModule self) {
				o.toggleSprint().set(true);
			}

			public void restore(net.minecraft.client.Options o, String s) {
				o.toggleSprint().set(Boolean.parseBoolean(s));
			}
		});
	public static final OptionTweakModule TOGGLE_SNEAK = new OptionTweakModule("togglesneak", "Toggle Sneak", "Skradanie bez trzymania",
		"Włącza opcję gry „Skradanie: przełączanie”: jedno wciśnięcie włącza skradanie, drugie wyłącza.", Category.PVP, false,
		new OptionTweakModule.Tweak() {
			public String save(net.minecraft.client.Options o) {
				return String.valueOf(o.toggleCrouch().get());
			}

			public void apply(net.minecraft.client.Options o, OptionTweakModule self) {
				o.toggleCrouch().set(true);
			}

			public void restore(net.minecraft.client.Options o, String s) {
				o.toggleCrouch().set(Boolean.parseBoolean(s));
			}
		});
	public static final OptionTweakModule NO_HURTCAM = new OptionTweakModule("nohurtcam", "No Hurt Cam", "Mniej trzęsienia przy ciosie",
		"Zmniejsza przechył kamery po otrzymaniu obrażeń (opcja gry „Przechył przy obrażeniach”).", Category.PVP, false,
		new OptionTweakModule.Tweak() {
			public String save(net.minecraft.client.Options o) {
				return String.valueOf(o.damageTiltStrength().get());
			}

			public void apply(net.minecraft.client.Options o, OptionTweakModule self) {
				o.damageTiltStrength().set((double) self.slider());
			}

			public void restore(net.minecraft.client.Options o, String s) {
				o.damageTiltStrength().set(Mth.clamp(Double.parseDouble(s), 0, 1));
			}
		}, "Przechył", 0, v -> Math.round(v * 100) + "%");

	// ---- Performance ----
	public static final FpsBoostModule FPS_BOOST = new FpsBoostModule();
	public static final TextHudModule FPS = new TextHudModule("fps", "FPS Counter", "Klatki na sekundę",
		"Licznik klatek: zielony od 60, złoty od 30, poniżej czerwony.", Category.PERFORMANCE, "FPS", 1, 0.24F,
		(self, mc, p) -> String.valueOf(p ? 144 : mc.getFps()),
		(self, mc, v) -> {
			int fps = Integer.parseInt(v);
			return fps >= 60 ? Theme.GREEN : fps >= 30 ? Theme.GOLD : Theme.RED;
		});
	public static final TextHudModule MEMORY = new TextHudModule("memory", "Pamięć RAM", "Zużycie pamięci gry",
		"Ile pamięci zajmuje gra z tej, którą dostała w ustawieniach profilu.", Category.PERFORMANCE, "RAM", 1, 0.66F,
		(self, mc, p) -> {
			Runtime r = Runtime.getRuntime();
			long used = (r.totalMemory() - r.freeMemory()) >> 20;
			long max = r.maxMemory() >> 20;
			return used + " / " + max + " MB  (" + (max == 0 ? 0 : used * 100 / max) + "%)";
		},
		(self, mc, v) -> {
			int pct = Integer.parseInt(v.substring(v.indexOf('(') + 1, v.indexOf('%')));
			return pct < 70 ? Theme.TEXT : pct < 90 ? Theme.GOLD : Theme.RED;
		});

	// ---- Other ----
	public static final ZoomModule ZOOM = new ZoomModule();
	public static final AnimationsModule ANIMATIONS = new AnimationsModule();
	public static final OptionTweakModule FULLBRIGHT = new OptionTweakModule("fullbright", "Jasność", "Najjaśniejsze ustawienie",
		"Ustawia jasność gry na „Jasno”, czyli maksimum dostępne w opcjach. Po wyłączeniu wraca Twoja jasność.", Category.OTHER, false,
		new OptionTweakModule.Tweak() {
			public String save(net.minecraft.client.Options o) {
				return String.valueOf(o.gamma().get());
			}

			public void apply(net.minecraft.client.Options o, OptionTweakModule self) {
				o.gamma().set(1.0);
			}

			public void restore(net.minecraft.client.Options o, String s) {
				o.gamma().set(Mth.clamp(Double.parseDouble(s), 0, 1));
			}
		});
	public static final OptionTweakModule NO_BOBBING = new OptionTweakModule("nobobbing", "Bez kołysania", "Stabilna kamera przy chodzeniu",
		"Wyłącza kołysanie widoku podczas chodzenia (opcja gry „Kołysanie widoku”).", Category.OTHER, false,
		new OptionTweakModule.Tweak() {
			public String save(net.minecraft.client.Options o) {
				return String.valueOf(o.bobView().get());
			}

			public void apply(net.minecraft.client.Options o, OptionTweakModule self) {
				o.bobView().set(false);
			}

			public void restore(net.minecraft.client.Options o, String s) {
				o.bobView().set(Boolean.parseBoolean(s));
			}
		});
	public static final ClearWeatherModule CLEAR_WEATHER = new ClearWeatherModule();
	public static final TextHudModule SESSION = new TextHudModule("session", "Czas sesji", "Jak długo grasz",
		"Ile czasu minęło od wejścia do świata lub na serwer.", Category.OTHER, "Sesja", 0, 0.54F,
		(self, mc, p) -> {
			long s = p ? 4980 : PvpStats.sessionMillis() / 1000;
			return s >= 3600 ? String.format(Locale.ROOT, "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60) : String.format(Locale.ROOT, "%d:%02d", s / 60, s % 60);
		});
	public static final ThemeModule THEME = new ThemeModule();

	public static final List<Module> ALL = List.of(
		INFO, MINIMAP, ARMOR, POTIONS, COORDS, COMPASS, CLOCK, DAYTIME, SERVER,
		KEYSTROKES, CROSSHAIR, CPS, COMBO, REACH, PING, SPEED, ITEMS, TOGGLE_SPRINT, TOGGLE_SNEAK, NO_HURTCAM,
		FPS_BOOST, FPS, MEMORY,
		ZOOM, ANIMATIONS, FULLBRIGHT, NO_BOBBING, CLEAR_WEATHER, SESSION, THEME);

	/** HUD elements in the order they claim space: the big panels first. */
	public static final List<Module> HUD_ORDER;

	static {
		List<Module> order = new ArrayList<>(List.of(INFO, MINIMAP, ARMOR, POTIONS, KEYSTROKES));
		for (Module m : ALL) if (m.isHud() && !order.contains(m)) order.add(m);
		HUD_ORDER = List.copyOf(order);
	}

	private Modules() {
	}
}
