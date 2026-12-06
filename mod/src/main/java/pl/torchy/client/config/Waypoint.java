package pl.torchy.client.config;

/** A point the player saved; shown on the minimap. */
public record Waypoint(String name, int x, int y, int z, int color) {
}
