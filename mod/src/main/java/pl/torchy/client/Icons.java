package pl.torchy.client;

import java.util.HashMap;
import java.util.Map;
import net.minecraft.client.gui.GuiGraphicsExtractor;

/** Torchy's own 16×16 pixel-art icons in the theme colours (no game textures). */
public final class Icons {
	private static final Map<String, String[]> ICONS = new HashMap<>();

	private Icons() {
	}

	private static int color(char c) {
		return switch (c) {
			case 'k' -> 0xFF0B0D1A; // outline
			case 'N' -> 0xFF5B6080;
			case 'n' -> 0xFF3A3F5C;
			case 'f' -> 0xFF1B1F36; // key face
			case 'o' -> Theme.ORANGE;
			case 'y' -> Theme.GOLD;
			case 'Y' -> 0xFFFFD76A;
			case 'w' -> 0xFFFFF7E6;
			case 'l' -> 0xFFC9CEDD;
			case 'r' -> Theme.RED;
			case 'b' -> 0xFF7A4E2C;
			case 'B' -> 0xFF3F2A1A;
			case 't' -> 0xFFD2A676;
			case 'h' -> 0xFF8F6B46;
			case 'g' -> 0xFF5A9A45;
			case 'G' -> 0xFF2F6A2C;
			case 'c' -> 0xFF2F78BD;
			case 'e' -> 0xFF5CC8FF;
			case 'm' -> Theme.GREEN;
			case 's' -> 0xFFD8C88A;
			default -> 0;
		};
	}

	private static void put(String id, String... rows) {
		ICONS.put(id, rows);
	}

	static {
		put("keystrokes",
			"................", "..kkkkkkkkkkkk..", ".kNNNNNNNNNNNNk.", ".kNffffffffffNk.",
			".kNfyffffffyfNk.", ".kNfyffffffyfNk.", ".kNfyffyyffyfNk.", ".kNfyfyffyfyfNk.",
			".kNfyyffffyyfNk.", ".kNfyffffffyfNk.", ".kNffffffffffNk.", ".knnnnnnnnnnnnk.",
			".knnnnnnnnnnnnk.", "..kkkkkkkkkkkk..", "................", "................");
		put("armor",
			"................", "..kkkk....kkkk..", ".kyyyyk..kyyyyk.", ".kyooyykkyyooyk.",
			".kyooooyyooooyk.", "..kyoooooooooyk.", "...kyoooooooyk..", "...kyowoooooyk..",
			"...kyoooooooyk..", "...kyoooooooyk..", "...kyyyyyyyyyk..", "....kkkkkkkkk...",
			"................", "................", "................", "................");
		put("potions",
			"......kkkk......", "......kbbk......", "......kbbk......", ".....kllllk.....",
			"......kllk......", ".....kllllk.....", "....kllllllk....", "...klllwllllk...",
			"...kooooooook...", "...koyooooook...", "...kooooyoook...", "...kooooooook...",
			"....kooooook....", ".....kkkkkk.....", "................", "................");
		put("info",
			".......y........", "......yo........", "......oyo.......", ".....oyYyo......",
			".....oYwYo......", ".....ryYyr......", "......ryr.......", "....tttttttt....",
			".....hhhhhh.....", "......bbbb......", "......bBbb......", "......bbBb......",
			"......bbbb......", ".......bb.......", ".......Bb.......", "......tttt......");
		put("minimap",
			"................", ".kkkkkkkkkkkkkk.", ".kggGggggccccgk.", ".kgGGgggcccccgk.",
			".kgggggsccccsgk.", ".kgggoyyogssggk.", ".kgggyyyygggggk.", ".kGgggyyggggGgk.",
			".kGGgggyggggGGk.", ".kccgggggggGGgk.", ".kcccgggsggGggk.", ".kccccggssgggGk.",
			".kkkkkkkkkkkkkk.", "................", "................", "................");
		put("fpsboost",
			".........kkkk...", "........kyyk....", ".......kyyk.....", "......kyyk......",
			".....kyyk.......", "....kyykkkkk....", "...kyyyyyyyk....", "...kkkkkyyk.....",
			"......kook......", ".....kook.......", "....kook........", "...kok..........",
			"..kk............", "................", "................", "................");
		put("animations",
			"...........kk...", "..........kwwk..", ".........kwwyk..", "........kwwyyk..",
			".......kwwyyk...", "......kwwyyk....", ".....kwwyyk.....", "....kwwyyk......",
			"....kwyyk.......", "...kwyyk........", "...kyyk.........", "..kok...........",
			".ko.............", "ko..............", "................", "................");
		put("crosshair",
			"................", ".......kk.......", "......kyyk......", "......kyyk......",
			"......kyyk......", ".......kk.......", ".kkkk..kk..kkkk.", "kyyyyk.yy.kyyyyk",
			"kyyyyk.yy.kyyyyk", ".kkkk..kk..kkkk.", ".......kk.......", "......kyyk......",
			"......kyyk......", "......kyyk......", ".......kk.......", "................");
		put("theme",
			".......kk.......", "......kook......", "......kook......", ".....kooook.....",
			".....kooook.....", "....koooooYk....", "...koooooooYk...", "...kooyyyooYk...",
			"...koyyyyyyok...", "...koyyyyyyok...", "....koyyyyok....", ".....kkkkkk.....",
			"................", "................", "................", "................");
		put("fps",
			"................", ".kkkkkkkkkkkkkk.", ".kffffffffffffk.", ".kffffffffffmfk.",
			".kfffffffffmmfk.", ".kffffffmfmmmfk.", ".kfffffmmfmmmfk.", ".kffmfmmmfmmmfk.",
			".kfmmfmmmfmmmfk.", ".kffffffffffffk.", ".kkkkkkkkkkkkkk.", "......kNNk......",
			"....kkNNNNkk....", "....kkkkkkkk....", "................", "................");
		put("cps",
			"................", ".....kkkkkk.....", "....kyyykllk....", "....kyyykllk....",
			"....kyyykllk....", "....kkkkkkkk....", "....kllllllk....", "....kllllllk....",
			"....kllllllk....", "....kllllllk....", "....kllllllk....", ".....kllllk.....",
			"......kkkk......", "................", "................", "................");
		put("coords",
			"................", "...k............", "..kyk...........", ".kyyyk..........",
			"...y............", "...y............", "...y............", "...y............",
			"...y............", "...y........k...", "...y........ok..", "...yoooooooooook",
			"...ye.......ok..", "...y.e......k...", "...y..e.........", "........e.......");
		put("compass",
			"................", ".....yyyyyy.....", "...yyffffffyy...", "..yffffrrffffy..",
			"..yffffrrffffy..", ".yfffffrrfffffy.", ".yfffffrrfffffy.", ".yffffkyykffffy.",
			".yffffkyykffffy.", ".yfffffwwfffffy.", ".yfffffwwfffffy.", "..yffffwwffffy..",
			"..yffffwwffffy..", "...yyffffffyy...", ".....yyyyyy.....", "................");
		put("clock",
			"................", ".....kkkkkk.....", "...kkwwwwwwkk...", "..kwwwwyywwwwk..",
			"..kwwwwkwwwwwk..", ".kwwwwwkwwwwwwk.", ".kwwwwwkwwwwwwk.", ".kywwwwkkkkwwyk.",
			".kwwwwwwwwwwwwk.", ".kwwwwwwwwwwwwk.", "..kwwwwwwwwwwk..", "..kwwwwyywwwwk..",
			"...kkwwwwwwkk...", ".....kkkkkk.....", "................", "................");
		put("ping",
			"................", "................", "............mm..", "............mm..",
			".........mm.mm..", ".........mm.mm..", "......mm.mm.mm..", "......mm.mm.mm..",
			"...mm.mm.mm.mm..", "...mm.mm.mm.mm..", "...mm.mm.mm.mm..", "..kkkkkkkkkkkkk.",
			"................", "................", "................", "................");
		put("speed",
			"................", "................", "..........k.....", "..........kk....",
			".nnnn.....kyk...", "......kkkkkyyk..", "..nnn.kyyyyyyyk.", "......kkkkkyyk..",
			".nnnn.....kyk...", "..........kk....", "..........k.....", "................",
			"................", "................", "................", "................");
		put("memory",
			"................", "................", "................", "kkkkkkkkkkkkkkkk",
			"kGGGGGGGGGGGGGGk", "kGkkkGkkkGkkkGGk", "kGkNkGkNkGkNkGGk", "kGkkkGkkkGkkkGGk",
			"kGGGGGGGGGGGGGGk", "kkykykykykykykkk", "..y.y.y.y.y.y...", "................",
			"................", "................", "................", "................");
		put("session",
			"................", "...kkkkkkkkkk...", "...kbbbbbbbbk...", "....kyyyyyyk....",
			"....kyyyyyyk....", ".....kyyyyk.....", "......kyyk......", ".......kk.......",
			"......kllk......", ".....kllylk.....", "....kllyyllk....", "....kyyyyyyk....",
			"...kbbbbbbbbk...", "...kkkkkkkkkk...", "................", "................");
		put("combo",
			"kk............kk", "kwk..........kwk", ".kwk........kwk.", "..kwk......kwk..",
			"...kwk....kwk...", "....kwk..kwk....", ".....kwkkwk.....", "......kwwk......",
			"......kwwk......", ".....kwkkwk.....", "..k.kwk..kwk.k..", "..kkbk....kbkk..",
			"...kbk....kbk...", "..kbkk....kkbk..", ".kbk........kbk.", ".kk..........kk.");
		put("reach",
			"................", "................", "................", "................",
			"..k..........k..", ".kk..........kk.", "kyyyyyyyyyyyyyyk", ".kk..........kk.",
			"..k..........k..", "................", ".o..o..o..o..o..", ".oooooooooooooo.",
			"................", "................", "................", "................");
		put("daytime",
			".......y........", "...y...y...y....", "....y.....y.....", ".......yy.......",
			"......yYYy......", "..yy.yYwwYy.yy..", "......yYYy......", ".......yy.......",
			"....y.....y.....", "...y...y...y....", ".......y........", "................",
			"................", "................", "................", "................");
		put("server",
			"................", "..kkkkkkkkkkkk..", "..knnnnnnnnnnk..", "..knmnnnnnNNnk..",
			"..knnnnnnnnnnk..", "..kkkkkkkkkkkk..", "..knnnnnnnnnnk..", "..knonnnnnNNnk..",
			"..knnnnnnnnnnk..", "..kkkkkkkkkkkk..", "..knnnnnnnnnnk..", "..knmnnnnnNNnk..",
			"..knnnnnnnnnnk..", "..kkkkkkkkkkkk..", "................", "................");
		put("items",
			"................", "......kkkk......", ".....kbttbk.....", "......kttk......",
			".....kbbbbk.....", "....kbbbbbbk....", "...kbbhhhhbbk...", "...kbhbbbbhbk...",
			"...kbbbyybbbk...", "...kbbbyybbbk...", "...kbbbbbbbbk...", "....kbbbbbbk....",
			".....kkkkkk.....", "................", "................", "................");
		put("togglesprint",
			"................", "................", "..kk....kk......", "..kok...kok.....",
			"...kok...kok....", "....kok...kok...", ".....kok...kok..", "....kok...kok...",
			"...kok...kok....", "..kok...kok.....", "..kk....kk......", "................",
			"................", "................", "................", "................");
		put("togglesneak",
			"................", "..k..........k..", "..kyk......kyk..", "...kyk....kyk...",
			"....kyk..kyk....", ".....kykkyk.....", "......kyyk......", ".......kk.......",
			"..k..........k..", "..kyk......kyk..", "...kyk....kyk...", "....kyk..kyk....",
			".....kykkyk.....", "......kyyk......", ".......kk.......", "................");
		put("fullbright",
			"................", ".....kkkkkk.....", "....kYYYYwwk....", "...kYYYYYYwwk...",
			"...kYYYYYYYwk...", "...kYYYYYYYYk...", "...kyYYYYYYyk...", "....kyYYYYyk....",
			".....kyyyyk.....", ".....kllllk.....", ".....knnnnk.....", ".....kllllk.....",
			"......kkkk......", "................", "................", "................");
		put("nohurtcam",
			"................", "...kkk....kkk...", "..krrrk..krrrk..", ".krrwrrkkrrrrrk.",
			".krwrrrrrrrrrrk.", ".krrrrrrrrrrrrk.", "..krrrrrrrrrrk..", "...krrrrrrrrk...",
			"....krrrrrrk....", ".....krrrrk.....", "......krrk......", ".......kk.......",
			"................", "................", "................", "................");
		put("nobobbing",
			"................", "................", "................", "................",
			"kkkkkkkkkkkkkkkk", "kyyyyyykkyyyyyyk", "kyyyykmmmmkyyyyk", "kyyyykmmmmkyyyyk",
			"kyyyyyykkyyyyyyk", "kkkkkkkkkkkkkkkk", "................", "................",
			"................", "................", "................", "................");
		put("zoom",
			"................", "...kkkkk........", "..keeeeek.......", ".keewweeek......",
			".kewweeeek......", ".keweeeeek......", ".keeeeeeek......", ".keeeeeeek......",
			"..keeeeek.......", "...kkkkkbk......", "........kbk.....", ".........kbk....",
			"..........kbk...", "...........kbk..", "............kk..", "................");
		put("clearweather",
			"..........y.....", "......y...y...y.", ".......y.yyy.y..", "........yyyyy...",
			".......yyyyyyy..", "....kkkkyyyyy...", "...klllllky.y...", "..kllwwlllkkk...",
			".kllwlllllllllk.", ".klllllllllllllk", ".klllllllllllllk", "..kkkkkkkkkkkkk.",
			"................", "................", "................", "................");
		put("gear",
			"......kkkk......", "...kk.kyyk.kk...", "..kyykkyykkyyk..", "..kyyyyyyyyyyk..",
			"...kyyykkyyyk...", ".kkyyykffkyyykk.", ".kyyykffffkyyyk.", ".kyyykffffkyyyk.",
			".kkyyykffkyyykk.", "...kyyykkyyyk...", "..kyyyyyyyyyyk..", "..kyykkyykkyyk..",
			"...kk.kyyk.kk...", "......kkkk......", "................", "................");
		put("globe",
			"......kkkk......", "....kkeeeekk....", "...keeggeeeek...", "..keggggeeeeek..",
			"..keggggggeeek..", ".keeegggeeeggek.", ".keeeggeeeggggk.", ".keeeeeeeegggek.",
			".keeeeeggegggek.", ".keeeeegggeeeek.", "..keeeeggeeeek..", "..keeeeegeeeek..",
			"...keeeeeeeek...", "....kkeeeekk....", "......kkkk......", "................");
		put("access",
			"......kkkk......", ".....kwwwwk.....", ".....kwwwwk.....", "......kkkk......",
			".kkkkkkkkkkkkk..", ".kwwwwwwwwwwwk..", ".kkkkkwwwkkkkk..", ".....kwwwk......",
			".....kwwwk......", "....kwwkwwk.....", "....kwk.kwk.....", "...kwk...kwk....",
			"...kk.....kk....", "................", "................", "................");
		put("quit",
			"......krrk......", "...kk.krrk.kk...", "..krrkkrrkkrrk..", ".krrk.krrk.krrk.",
			".krk..krrk..krk.", "krk...krrk...krk", "krk....kk....krk", "krk..........krk",
			"krk..........krk", ".krk........krk.", ".krrk......krrk.", "..krrkk..kkrrk..",
			"...kkrrrrrrkk...", ".....kkkkkk.....", "................", "................");
		put("world",
			"................", ".kkkkkkkkkkkkkk.", ".kggggggGggggggk", ".kgGgggggggGgggk",
			".kggggGggggggggk", ".kbbbbbbbbbbbbbk", ".kbhbbbbbbhbbbbk", ".kbbbbbhbbbbbbbk",
			".kbbbbbbbbbbbhbk", ".kbbhbbbbbbbbbbk", ".kbbbbbbbhbbbbbk", ".kbbbbbbbbbbbbbk",
			".kkkkkkkkkkkkkk.", "................", "................", "................");
	}

	/** Draws the icon of a module id at x, y; {@code scale} pixels per icon pixel. */
	public static void draw(GuiGraphicsExtractor g, String id, int x, int y, int scale) {
		String[] rows = ICONS.get(id);
		if (rows == null) return;
		for (int row = 0; row < rows.length; row++) {
			String line = rows[row];
			int col = 0;
			while (col < line.length()) {
				char c = line.charAt(col);
				int end = col + 1;
				while (end < line.length() && line.charAt(end) == c) end++;
				int argb = color(c);
				if (argb != 0) g.fill(x + col * scale, y + row * scale, x + end * scale, y + (row + 1) * scale, argb);
				col = end;
			}
		}
	}

	/** Same as {@link #draw} at half size (8×8), for small HUD labels. */
	public static void drawSmall(GuiGraphicsExtractor g, String id, int x, int y) {
		g.pose().pushMatrix();
		g.pose().translate(x, y);
		g.pose().scale(0.5F, 0.5F);
		draw(g, id, 0, 0, 1);
		g.pose().popMatrix();
	}
}
