package pl.torchy.client.config;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonParseException;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;
import net.fabricmc.loader.api.FabricLoader;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** config/torchy-client.json: module states, waypoints and the options FPS Boost changed. */
public final class TorchyConfig {
	private static final Logger LOG = LoggerFactory.getLogger("torchy");
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final int MAX_WAYPOINTS = 64;
	private static TorchyConfig instance;

	public Map<String, ModuleState> modules = new LinkedHashMap<>();
	/** Waypoints per world ("sp:<name>/<dimension>" or "mp:<address>/<dimension>"). */
	public Map<String, List<Waypoint>> waypoints = new HashMap<>();
	/** Video options from before FPS Boost was switched on, restored when it is switched off. */
	public Map<String, String> fpsBackup = new HashMap<>();
	/** Game options from before a tweak module (Toggle Sprint, Jasność...) changed them, keyed by module id. */
	public Map<String, String> optionBackup = new HashMap<>();

	private static Path path() {
		return FabricLoader.getInstance().getConfigDir().resolve("torchy-client.json");
	}

	public static TorchyConfig get() {
		if (instance == null) {
			instance = load();
		}
		return instance;
	}

	private static TorchyConfig load() {
		Path p = path();
		if (Files.isRegularFile(p)) {
			try {
				TorchyConfig c = GSON.fromJson(Files.readString(p, StandardCharsets.UTF_8), TorchyConfig.class);
				if (c != null) {
					if (c.modules == null) c.modules = new LinkedHashMap<>();
					if (c.waypoints == null) c.waypoints = new HashMap<>();
					if (c.fpsBackup == null) c.fpsBackup = new HashMap<>();
					if (c.optionBackup == null) c.optionBackup = new HashMap<>();
					return c;
				}
			} catch (IOException | JsonParseException e) {
				LOG.warn("Torchy: nie udało się wczytać {}, używam domyślnych ustawień: {}", p, e.getMessage());
			}
		}
		return new TorchyConfig();
	}

	public void save() {
		Path p = path();
		try {
			Files.createDirectories(p.getParent());
			Path tmp = p.resolveSibling("torchy-client.json.tmp");
			Files.writeString(tmp, GSON.toJson(this), StandardCharsets.UTF_8);
			Files.move(tmp, p, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
		} catch (IOException e) {
			LOG.warn("Torchy: nie udało się zapisać {}: {}", p, e.getMessage());
		}
	}

	public ModuleState module(String id, Supplier<ModuleState> defaults) {
		return modules.computeIfAbsent(id, k -> defaults.get());
	}

	public List<Waypoint> waypoints(String world) {
		return waypoints.getOrDefault(world, List.of());
	}

	public boolean addWaypoint(String world, Waypoint w) {
		List<Waypoint> list = waypoints.computeIfAbsent(world, k -> new ArrayList<>());
		if (list.size() >= MAX_WAYPOINTS) return false;
		list.add(w);
		return true;
	}

	public void clearWaypoints(String world) {
		waypoints.remove(world);
	}
}
