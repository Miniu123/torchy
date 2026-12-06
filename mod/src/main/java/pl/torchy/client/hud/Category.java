package pl.torchy.client.hud;

public enum Category {
	HUD("HUD"),
	PVP("PvP"),
	PERFORMANCE("Wydajność"),
	OTHER("Inne");

	public final String label;

	Category(String label) {
		this.label = label;
	}
}
