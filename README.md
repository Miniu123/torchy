# Torchy

Wieloplatformowy launcher do **Minecraft: Java Edition** (Windows, macOS, Linux), zbudowany w **Rust + Tauri 2**.

> Torchy nie jest oficjalnym produktem Minecraft. Nie jest zatwierdzony przez Mojang ani Microsoft ani z nimi powiązany.

## Stan projektu

### Działa (zweryfikowane)

- **Wygląd**: nocny motyw „cozy & PvP”: granatowe niebo z gwiazdami i księżycem, ognisko i miecz na krawędziach, bursztynowe akcenty pochodni i karmazynowe akcenty walki (animacje wyłączają się przy „ogranicz ruch”). Generowane okładki wersji i profili też są nocne: gwiazdy, księżyc, światła w oknach i świetliki. Własny pasek tytułu (minimalizuj / maksymalizuj / zamknij) i płynne przewijanie list wersji.
- **Interfejs**: górny pasek na każdym ekranie (logo TORCHY z pochodnią / FOR JAVA EDITION, Start, Profile, Cosmetics, Ustawienia, konto),
  na starcie kafelki wersji głównych gry (wybór wersji), a obok panel **GRAJ**: przycisk **PLAY** z wersją, nazwą profilu i modloaderem, podwersje wybranej wersji głównej oraz profile wybranej podwersji; przycisk ⋯ otwiera zarządzanie profilami tej wersji; pasek statusu (wersja launchera,
  wersja gry, stan logowania, profil, log). Animacje wejścia widoków, okien i list (wyłączane przez systemowe „ogranicz ruch”).
  Układ jest responsywny. Obsługa klawiatury: Tab, Enter, **Esc** (powrót / zamknięcie okna dialogowego), skip link, widoczny fokus.
  Natywne `<dialog>` z uwięzionym fokusem, `aria-live` dla statusu i błędów, `progressbar`, `prefers-reduced-motion`, `forced-colors`.
- **Prosty przepływ**: na ekranie głównym duży przycisk **▶ PLAY** od razu uruchamia aktywny profil (postęp widać
  na karcie), a strzałka **▾** obok pozwala szybko zmienić profil. Kliknięcie okładki wersji otwiera panel, w którym wybierasz podwersję i modloader i jednym przyciskiem grasz (istniejący profil) albo tworzysz profil i grasz.
  Przy pierwszym starcie przewodnik **Pierwsze kroki** prowadzi przez EULA → logowanie → pierwszy profil.
  Przycisk konta jest w prawym górnym rogu. Settings mają zakładki i ostrzegają przed niezapisanymi zmianami.
- **Profile** (jak instancje w Prism Launcher): nazwa, **grupa**, wersja gry, opcjonalny modloader, **okładka**
  (motyw pikselowej grafiki), **notatki**, własne RAM/argumenty JVM, **Java tylko dla profilu** i **rozmiar okna gry**
  oraz własny folder (`saves`, `mods`, `resourcepacks`, `config`…). Launcher liczy **czas gry** każdego profilu.
  Usuwanie przenosi folder **do kosza systemowego**, skąd da się go przywrócić.
- **Lista profili**: okładki w siatce, wyszukiwarka, sortowanie (ostatnio grane, nazwa, wersja, czas gry, data utworzenia),
  filtr modloadera i zwijane grupy. Ustawienia listy są zapamiętywane.
- **Strona profilu** (kliknięcie okładki): duży przycisk Graj, statystyki (czas gry, rozmiar na dysku, mody, światy,
  zrzuty ekranu), ustawienia uruchamiania i notatki. Zakładka **Światy** pokazuje światy z ikoną, datą i rozmiarem,
  robi **kopię zapasową świata do .zip** (folder `backups` profilu), **przywraca kopię** do nowego folderu w `saves`
  (istniejący świat nigdy nie jest nadpisywany) i usuwa światy oraz kopie do kosza.
- **Szybkie otwieranie folderów**: menu „📁 Folder” przy każdym profilu (profil, mods, saves, resourcepacks, shaderpacks,
  config, screenshots, logs, crash-reports) oraz foldery wspólne (dane gry, wszystkie profile, launcher).
- **Paczki zasobów i shadery z Modrinth** (strona profilu → Dodatki): wyszukiwanie tylko wersji dla wersji gry profilu,
  pobieranie z cdn.modrinth.com z weryfikacją SHA-1 i SHA-512 do `resourcepacks/` lub `shaderpacks/`, nowsza wersja
  zastępuje starszą, usuwanie do kosza; paczki wrzucone ręcznie też są widoczne. Paczki zasobów działają też bez modloadera,
  przy shaderach launcher przypomina o Iris (Fabric/Quilt) lub Oculus (Forge/NeoForge).
- **Galeria zrzutów ekranu** (strona profilu → Zrzuty ekranu): miniatury z `screenshots/` (pamięć podręczna w
  `.torchy-thumbs/` profilu), podgląd w oknie ze strzałkami, otwieranie w systemowej przeglądarce zdjęć, usuwanie do kosza.
- **Powiadomienia systemowe**, gdy okno launchera jest w tle: koniec długiego pobierania, błąd przygotowania i gra
  zamknięta z błędem. Wyłącznik w Ustawieniach → Gra.
- **Konta offline (alt)** w Ustawieniach → Konto: dodatkowe nazwy gracza do wyboru w „Graj jako” (też w menu konta).
  Działają **tylko przy zalogowanym koncie Microsoft z Minecraft: Java Edition** — backend sprawdza sesję i własność gry
  przed każdym uruchomieniem, więc to nie jest sposób na grę bez kupionej gry. Gra dostaje nazwę, standardowy offline UUID
  i `userType=legacy`, **bez tokenu Microsoft**: działa singleplayer, LAN i serwery z `online-mode=false`, zwykłe serwery odmówią.
- **Skróty klawiszowe**: Enter (Graj na ekranie Start), Ctrl+N (nowy profil), Ctrl+L (log), Ctrl+, (ustawienia),
  Ctrl+1–4 (sekcje), Esc (wstecz). Lista w Ustawieniach → Gra.
- **Mody z Modrinth** (profile z Fabric/Quilt/Forge/NeoForge, przycisk „Mody”). Wyszukiwanie zgodne z wersją gry
  i modloaderem profilu (profile Quilt widzą też mody Fabric). Przed instalacją pokazuje się plan z **automatycznie
  dobranymi wymaganymi zależnościami**. Pliki są weryfikowane SHA-1 i SHA-512. Zainstalowane mody można włączać, wyłączać
  (`.jar.disabled`), usuwać do kosza i aktualizować. Mody wrzucone ręcznie też są widoczne. Na żywo sprawdzona instalacja
  Mod Menu z Fabric API i Text Placeholder API.
- **Zatrzymanie gry** („■ Zatrzymaj grę”, wymuszone zamknięcie jak „Kill” w Prism) i **duplikowanie profilu**
  (ze światami i modami), w menu „⋯” karty profilu.
- **Okładki wersji** na ekranie głównym: wersje główne (26.3, 1.21, 1.20…) z pikselowymi grafikami generowanymi w aplikacji (`ui/js/art.js`, bez oficjalnych grafik Mojang), kliknięcie wybiera wersję główną, a w panelu GRAJ wybiera się jej podwersję i profil. Wybranie podwersji uaktywnia jej ostatnio grany profil; gdy podwersja nie ma profilu, PLAY tworzy profil Vanilla i uruchamia grę. Profile z modloaderem tworzy się i edytuje w Profile (przycisk ⋯ pokazuje tylko profile danej wersji).
- **Modloadery**: Fabric, Quilt, Forge, NeoForge — wybór wersji modloadera dla wersji gry. Na żywo sprawdziłem
  listy wersji, profile Fabric/Quilt (w tym pobieranie sum `.sha1` dla Quilt) i odczyt instalatorów Forge/NeoForge dla 1.21.4.
- **Lista wersji** z oficjalnego `version_manifest_v2.json` (wydania, opcjonalnie snapshoty i wersje historyczne).
  Sprawdzone na żywych danych: wszystkie adresy są na liście dozwolonych hostów, a wszystkie identyfikatory przechodzą walidację.
- **EULA**: okno z linkiem do oficjalnej, aktualnej EULA, wymagane zaznaczenie potwierdzenia, zapis wyłącznie `{accepted, acceptedAt}`
  i możliwość wycofania zgody. Backend odmawia pobierania i uruchamiania bez zgody. Zgoda jest sprawdzana też tuż przed startem gry.
- **Ustawienia**: katalog gry (wybór lub domyślny dla systemu), Java (oficjalna od Mojang lub własna), RAM min/max z bezpiecznymi
  wartościami domyślnymi 512/2048 MB, dodatkowe argumenty JVM z blokadą niebezpiecznych opcji.
  Zapis, przywrócenie domyślnych, usunięcie wszystkich danych launchera.
- **Testy**: 80 testów jednostkowych oraz testy na żywych danych (metadane 26.3, 1.12.2, 1.7.10, indeks Javy
  i rozwiązywanie wszystkich modloaderów — bez pobierania plików gry Minecraft).
- Aplikacja kompiluje się bez ostrzeżeń i startuje na Linuksie (CachyOS, WebKitGTK 2.54). UI komunikuje się z backendem,
  co potwierdza połączenie z `piston-meta.mojang.com` zaraz po starcie.

### Zaimplementowane, ale niezweryfikowane end-to-end

Te elementy wymagają skonfigurowanego i zatwierdzonego client ID (patrz niżej), więc nie mogłem ich przetestować w całości:

- **Logowanie Microsoft**: OAuth 2.0 Authorization Code + PKCE w przeglądarce systemowej, Xbox Live, XSTS, Minecraft,
  sprawdzenie własności gry (entitlements), profil, refresh token w magazynie systemu, automatyczne odświeżanie, wylogowanie, obsługa błędów.
  Testami jednostkowymi objęte są PKCE, URL autoryzacji, parsowanie callbacku/`state` i kody błędów.
- **Pobieranie i uruchamianie gry**: klient, biblioteki, natywne, assety, konfiguracja logów, oficjalna Java, składanie argumentów,
  start procesu, log z cenzurą tokenu. Przycisk Play wymaga zalogowania, więc pełnego pobrania (~0,5–1 GB) ani startu gry nie wykonałem.
- **Uruchomienie gry z modloaderem**. Fabric i Quilt to proste scalenie wersji, więc ryzyko jest niewielkie.
  **Forge i NeoForge są oznaczone w UI jako eksperymentalne**: ich instalator uruchamia procesory (narzędzia Java
  z oficjalnego repozytorium modloadera), które łatają klienta gry. Bez zalogowania nie mogłem przejść tego etapu, bo procesory
  wymagają pobranego klienta Minecraft. Zaimplementowane jest: pobranie instalatora z SHA-1, rozpakowanie plików `maven/`,
  uruchomienie procesorów po stronie klienta, weryfikacja ich wyników sumami z `install_profile.json`.
  Stare instalatory bez pola `json` (bardzo stare Forge) są odrzucane z komunikatem.
- Kompilacja na **Windows i macOS** nie była sprawdzana (kod ma gałęzie `cfg` dla obu systemów).
- Konta z **Xbox Game Pass** nie były testowane pod kątem odpowiedzi endpointu entitlements.

### Demonstracyjne (wyraźnie oznaczone w UI etykietą DEMO)

- **Cosmetics**: przykładowe, nieaktywne kosmetyki. Nic nie zmieniają w grze i nie wymagają serwera.
- **Anulowanie pobierania**: przycisk **Anuluj** w panelu PLAY i w logu przerywa przygotowanie plików (także import
  paczki `.mrpack`). Niedokończone pliki są usuwane od razu, a pobrane i sprawdzone zostają, więc kolejne uruchomienie
  pobiera tylko resztę.
- **Tryb Torchy** (przełącznik pod PLAY, domyślnie włączony): mod **Torchy Client 2.0** dla Fabric 26.3
  (kod w [`mod/`](mod/README.md)): 30 modułów z własnymi ikonami (m.in. Keystrokes, CPS, Armor i Potion Status,
  minimapa terenu z punktami, kompas, koordynaty, zoom, Toggle Sprint, Item Counter, własny celownik, FPS Boost),
  menu główne w stylu launchera, okno modów pod Prawym Shiftem i edytor położenia HUD.
  Launcher ma mod wbudowany. Przed startem profilu Fabric 26.3 kopiuje go do `mods/` i doinstalowuje Fabric API
  z Modrinth (SHA-512), a przy wyłączonym trybie lub innym profilu usuwa go. Pod przełącznikiem jest przycisk
  „Utwórz profil Torchy”. Mod sprawdzony w grze automatycznym testem klienta Fabric (zrzuty HUD, menu i edytora).
  Uruchomienie przez launcher z prawdziwym kontem czeka na zatwierdzenie client ID.

### Nie zaimplementowane

- Kilka gier naraz.
- CurseForge (wymaga klucza API od CurseForge), eksport profilu do `.mrpack`.

Priorytety dalszych prac: [docs/ROADMAP.md](docs/ROADMAP.md).

## Profile i modloadery

- **PROFILES** (z menu głównego, albo „Profile” w górnej nawigacji podstron) pokazuje listę profili. Kliknięcie okładki
  otwiera stronę profilu, **Graj** uruchamia go (i ustawia jako aktywny), ikona folderu otwiera folder profilu lub jego
  podfolder, a **⋯** ma pozostałe akcje (aktywny, edycja, duplikat, usunięcie).
- **Log uruchomienia** i postęp pobierania otwierasz przyciskiem **Log** na pasku statusu (Esc zamyka). Przy błędzie
  uruchomienia otwiera się sam.
- Grupę wpisujesz w oknie profilu (podpowiadane są istniejące grupy). Profile bez grupy trafiają do „Bez grupy”.
- Kopia zapasowa i przywracanie świata są możliwe tylko przy zamkniętej grze (plik `session.lock` jest pomijany).
  Przy przywracaniu archiwum jest najpierw sprawdzane: ścieżki wychodzące poza folder świata, dowiązania symboliczne,
  brak `level.dat` i zbyt duża zawartość (ochrona przed „bombą zip”) kończą się błędem, zanim cokolwiek zostanie zapisane.
  Świat trafia do folderu tymczasowego i dopiero na końcu dostaje swoją nazwę.
- **Nowy profil** w Profile (albo ⋯ w panelu GRAJ → profile danej wersji) → wersja i modloader. Na ekranie głównym: wersja główna → podwersja → **PLAY** (bez profilu tworzy profil Vanilla).
- W oknie profilu wybierasz modloader i jego wersję. Lista pochodzi z serwera danego projektu, a stabilne/zalecane wersje są oznaczone.
- Mody instalujesz przyciskiem **Mody** (ikona puzzla, zakładka „Przeglądaj Modrinth”) albo wrzucasz pliki `.jar` do folderu `mods` profilu.
- **Importuj .mrpack** (lista profili) tworzy nowy profil z paczki Modrinth (format opisany na
  support.modrinth.com, „Modrinth Modpack Format”). Przed importem okno pokazuje wersję gry, modloader, liczbę i rozmiar plików,
  pliki opcjonalne do odznaczenia i ostrzeżenia. Zasady:
  - pliki z `files[]` są pobierane **tylko z `cdn.modrinth.com`** i muszą zgadzać się z SHA-1 i SHA-512 z paczki
    (format dopuszcza też GitHub i GitLab; takie pliki są pomijane i wypisane w oknie),
  - pliki tylko dla serwera (`env.client: unsupported`) i `server-overrides/` są pomijane; `overrides/`, a potem
    `client-overrides/` są kopiowane do folderu profilu,
  - ścieżki z paczki nie mogą wyjść poza folder profilu, dowiązania symboliczne są odrzucane, rozmiar jest ograniczony,
  - pliki `.jar` dołączone wprost do archiwum (nie da się ich sprawdzić sumą) wymagają osobnego potwierdzenia,
  - po błędzie częściowo utworzony profil jest usuwany; rozpoznane mody trafiają na listę modów z tytułami i aktualizacjami.
  Pliki samej gry i modloadera pobierają się przy pierwszym uruchomieniu profilu.
- Wspólne pliki (wersje, biblioteki, assety, Java, instalatory modloaderów) są w katalogu danych z Settings.
  Każda wersja jest pobierana raz, nawet jeśli używa jej kilka profili.

**Zmiana zasady „tylko oficjalne źródła”:** Minecraft nadal pochodzi wyłącznie z serwerów Mojang. Dla profili z modloaderem
lista dozwolonych hostów obejmuje też **oficjalne** serwery tych projektów: `meta.fabricmc.net`, `maven.fabricmc.net`,
`meta.quiltmc.org`, `maven.quiltmc.org`, `maven.minecraftforge.net`, `files.minecraftforge.net`, `maven.neoforged.net`.
Każdy plik jest weryfikowany SHA-1. Gdy profil nie podaje sumy, jest ona pobierana z pliku `.sha1` w tym samym repozytorium.
To chroni przed uszkodzeniem pliku, ale nie przed przejęciem samego serwera. Pliki bez sumy są odrzucane.
Mody pochodzą z Modrinth (`api.modrinth.com`, pliki z `cdn.modrinth.com`), tylko gdy sam je instalujesz. Ikony modów
WebView ładuje bezpośrednio z `cdn.modrinth.com`, bo CSP pozwala tylko na ten jeden zewnętrzny adres i tylko dla obrazków.
Mody piszą niezależni autorzy, więc instaluj tylko te, którym ufasz. Launcher sprawdza integralność plików, a nie ich treść.
Forge i NeoForge podczas instalacji uruchamiają własne narzędzia Java (procesory). Tak działa ich oficjalny instalator, a to jedyny
przypadek, w którym launcher wykonuje kod pochodzący spoza Mojang. Profile vanilla nie łączą się z żadnym z tych serwerów.

## Wymagana konfiguracja

**Logowanie Microsoft** wymaga Twojej rejestracji aplikacji w Microsoft Entra **oraz** zatwierdzenia jej przez Mojang
(formularz <https://aka.ms/mce-reviewappid>). Bez zatwierdzenia `api.minecraftservices.com` zwraca 403.
Szczegółowa instrukcja: [docs/MICROSOFT_AUTH.md](docs/MICROSOFT_AUTH.md).

Client ID wbudowujesz przy kompilacji z pliku `src-tauri/ms-client-id.txt` albo podajesz w zmiennej `TORCHY_MS_CLIENT_ID`.

## Uruchomienie lokalne

Wspólne: [Rust](https://rustup.rs) 1.80+ i Tauri CLI 2 (CLI jest potrzebne tylko do budowania instalatorów; do uruchomienia wystarczy `cargo`).

```bash
cargo install tauri-cli --version "^2" --locked
```

Frontend to statyczne pliki w `ui/`. Node.js ani npm nie są potrzebne.

### Linux

Zależności systemowe:

```bash
# Arch / CachyOS
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg
```

```bash
# Debian / Ubuntu
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Do zapamiętywania logowania potrzebny jest działający Secret Service (GNOME Keyring lub KWallet).

### macOS

```bash
xcode-select --install
```

### Windows

Zainstaluj „Microsoft C++ Build Tools” (Desktop development with C++) oraz WebView2 (Windows 10/11 mają go domyślnie).

### Start (wszystkie systemy)

```bash
cd src-tauri
cargo run
```

Client ID najprościej wbudować przy kompilacji: skopiuj `src-tauri/ms-client-id.example.txt` do
`src-tauri/ms-client-id.txt` (plik jest w `.gitignore`) i wpisz swój GUID — wtedy nie trzeba nic ustawiać w Settings.

Albo podaj client ID w zmiennej środowiskowej (Linux/macOS):

```bash
cd src-tauri && TORCHY_MS_CLIENT_ID=00000000-0000-0000-0000-000000000000 cargo run
```

Windows (PowerShell): `$env:TORCHY_MS_CLIENT_ID="…"; cargo run`

### Testy

```bash
cd src-tauri && cargo test
```

Testy na żywych serwerach Mojang i modloaderów (metadane i instalatory modloaderów, bez plików gry Minecraft):

```bash
cd src-tauri && cargo test -- --ignored live --nocapture
```

Mod Torchy Client (Java 25, Gradle). Przed budowaniem launchera zbuduj mod, żeby `build.rs` go wbudował:

```bash
cd mod && ./gradlew build
```

Test w grze (otwiera okno Minecrafta ze światem testowym i zapisuje zrzuty do `mod/build/run/clientGameTest/screenshots/`):

```bash
cd mod && ./gradlew runClientGameTest
```

## Budowanie instalatorów

```bash
cd src-tauri && cargo tauri build
```

Wyniki trafiają do `src-tauri/target/release/bundle/`: `.deb`/`.rpm`/`.AppImage` na Linuksie, `.app`/`.dmg` na macOS,
`.msi`/`.exe` (NSIS) na Windowsie. Instalatory buduje się na systemie docelowym.

Ikony aplikacji (w tym `.icns` dla macOS i `.ico` dla Windowsa) są już w `src-tauri/icons/`. Po zmianie
`icons/icon-source.png` (1024×1024) wygeneruj komplet od nowa:

```bash
cd src-tauri && cargo tauri icon icons/icon-source.png
```

Podpisywanie kodu (Windows Authenticode, macOS Developer ID + notaryzacja) jest wymagane, żeby system nie ostrzegał użytkowników.
Klucze podpisu przechowuj poza repozytorium (np. w sekretach CI).

### Aktualizacje launchera

Przy starcie Torchy pokazuje ekran ładowania z pochodnią i sprawdza
`https://github.com/Miniu123/torchy/releases/latest/download/latest.json` (`tauri-plugin-updater`, limit 8 s; bez
internetu albo bez wydania po prostu się uruchamia). Gdy jest nowsza wersja i włączone są automatyczne aktualizacje
(Ustawienia → Gra → Aktualizacje launchera), pobiera ją z paskiem postępu, sprawdza podpis, instaluje i uruchamia się
ponownie. Bez automatycznych aktualizacji pokazuje powiadomienie z przyciskiem „Zaktualizuj teraz”.

- Paczki są podpisane kluczem minisign. W `tauri.conf.json` jest tylko **klucz publiczny**; launcher odrzuca paczkę
  z niepasującym podpisem. Klucz prywatny leży w `~/.tauri/torchy.key` (poza repozytorium) — **zrób jego kopię**:
  bez niego nie da się wydać aktualizacji, którą przyjmą zainstalowane launchery.
- Sama instalacja działa w wersjach z instalatora: Windows (NSIS/MSI), macOS (.app) i Linux **AppImage**. Wersja
  deweloperska (`cargo run`) i paczki .deb/.rpm tylko informują o nowej wersji.
- Wydanie: podbij `version` w `src-tauri/tauri.conf.json` i `src-tauri/Cargo.toml`, potem `git tag v0.2.0 && git push --tags`.
  Workflow `.github/workflows/release.yml` zbuduje instalatory na 3 systemach, podpisze je i opublikuje wydanie
  z `latest.json`. Wymaga sekretów repozytorium: `TAURI_SIGNING_PRIVATE_KEY` (zawartość `~/.tauri/torchy.key`),
  `TORCHY_MS_CLIENT_ID` oraz — tylko jeśli klucz ma hasło — `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## Gdzie są dane

| Co | Gdzie |
|---|---|
| Ustawienia | `<config>/dev.torchy.launcher/settings.json` (Linux: `~/.config/…`, macOS: `~/Library/Application Support/…`, Windows: `%APPDATA%\…`) |
| Potwierdzenie EULA | `<config>/dev.torchy.launcher/eula-consent.json` (tylko flaga i data) |
| Profile | `<data>/dev.torchy.launcher/profiles/<id>/` (`profile.json` + `minecraft/` ze światami, modami, ustawieniami gry + `backups/` z kopiami światów). Linux: `~/.local/share/…`, macOS: `~/Library/Application Support/…`, Windows: `%APPDATA%\…` |
| Log uruchomienia | `<config>/dev.torchy.launcher/logs/latest-launch.log` (token ukryty) |
| Refresh token Microsoft | magazyn sekretów systemu, usługa `dev.torchy.launcher` |
| Wspólne pliki gry (domyślnie) | Linux `~/.minecraft`, macOS `~/Library/Application Support/minecraft`, Windows `%APPDATA%\.minecraft` |

Domyślny katalog gry ma ten sam układ co oficjalny launcher (`versions/`, `libraries/`, `assets/`, `runtime/`), więc pliki są współdzielone
i weryfikowane sumami. Jeśli wolisz je rozdzielić, wybierz inny katalog w Settings.

## Własne ikony profili

Na stronie profilu kliknij kwadrat obok nazwy (albo **⋯ → Własna ikona z pliku…**) i wybierz obraz PNG, JPG, WebP lub GIF
(do 10 MB i 8192×8192 px). Launcher dekoduje obraz, przycina go do kwadratu, skaluje do 128×128 (małe obrazy pixel-art
zostają ostre) i zapisuje od nowa jako `icon.png` obok `profile.json`. Oryginalny plik nie jest kopiowany ani zmieniany,
metadane są odrzucane. Ikona pojawia się na przycisku PLAY, w kafelkach profili i na liście profili.
**Przywróć ikonę automatyczną** usuwa ją i wraca do grafiki wersji.

## Logo modloaderów

Ikony w wyborze modloadera to oficjalne logo projektów, pobrane z ich stron i zapisane lokalnie w `ui/assets/loaders/`
(launcher nie ładuje ich z sieci): Fabric — fabricmc.net, Quilt — quiltmc.org, Forge — files.minecraftforge.net,
NeoForge — neoforged.net. Są znakami tych projektów i służą tylko do wskazania, który modloader wybierasz.
Ikona „Brak (vanilla)” jest własna — launcher nie używa grafik Mojang.

## Bezpieczeństwo i prywatność

- **Tylko oficjalne źródła**: pliki gry pochodzą wyłącznie z `piston-meta`/`piston-data`/`launchermeta`/`launcher.mojang.com`,
  `libraries.minecraft.net` i `resources.download.minecraft.net`, wyłącznie przez HTTPS. Modloadery pochodzą wyłącznie z oficjalnych serwerów
  swoich projektów (lista wyżej). Przekierowania są dozwolone tylko na hosty z tej listy.
- **Grafiki wersji**: obrazki z ogłoszeń aktualizacji pobierane są z `launchercontent.mojang.com` (lista
  `v2/javaPatchNotes.json`, tak jak w oficjalnym launcherze), tylko z folderu `/v2/images/`, z limitem rozmiaru.
  Launcher dekoduje je, przerabia na lekki pixel-art (96×128 i 280×120, paleta 64 kolorów) i trzyma tylko wynik w
  `cache/version-art/` katalogu ustawień. Grafiki należą do Mojang Studios (podpis na banerze wersji) i nie są
  dołączone do repozytorium. Wyłączenie w Ustawieniach → Gra usuwa pobrane pliki i zatrzymuje te zapytania.
  Grafika 1.12 (World of Color) pochodzi z oficjalnej osi czasu aktualizacji na `www.minecraft.net` (jeden stały adres).
  Dla 1.11 i starszych Mojang nie publikuje takich grafik, więc mają generowane plakaty z głównym motywem aktualizacji
  (rezydencja, niedźwiedź polarny, miasto Endu, monument oceaniczny, koń, dynie…). Na kafelkach jest nazwa aktualizacji (np. Tricky Trials) zamiast logo
  Minecrafta, które jest znakiem towarowym Mojang.
  Te same grafiki mają profile (ikona przycisku PLAY, karty, baner profilu), chyba że wybierzesz im własny motyw okładki.
- **Sumy kontrolne**: każdy plik ma SHA-1 z manifestu Mojang i jest zapisywany do pliku tymczasowego.
  Do docelowej lokalizacji trafia dopiero po zgodności sumy i rozmiaru. Niezgodny plik jest odrzucany.
- **Ścieżki z manifestów** są walidowane: blokada `..`, ścieżek bezwzględnych i wyjścia z katalogu (path traversal).
  Archiwa natywne rozpakowywane są przez `enclosed_name` (zip-slip), a dowiązania w środowisku Java nie mogą wskazywać poza katalog.
- **Brak niezweryfikowanego kodu**: launcher uruchamia tylko oficjalne pliki (Mojang, a w profilach z modloaderem także pliki tego modloadera).
  Mody, które sam dodasz do folderu `mods`, są Twoją decyzją; launcher ich nie sprawdza. Argumenty JVM wstrzykujące kod lub uruchamiające polecenia
  (`-javaagent`, `-agentpath`, `-agentlib`, `-Xbootclasspath`, `-XX:OnError`, `-XX:OnOutOfMemoryError`, zmiana classpath i inne) są blokowane.
  Zmienne `JAVA_TOOL_OPTIONS`, `_JAVA_OPTIONS`, `JDK_JAVA_OPTIONS` i `CLASSPATH` są usuwane ze środowiska procesu gry.
- **Brak telemetrii**: launcher łączy się tylko z usługami logowania (Microsoft, Xbox Live, Minecraft), hostami plików Mojang,
  a gdy ich używasz, także z serwerami modloaderów i Modrinth. Modrinth dostaje tylko zapytanie wyszukiwania, wersję gry i modloader.
- **WebView prawie bez sieci**: ścisłe CSP (`default-src 'self'`, brak inline scriptów i stylów). Jedyny wyjątek to obrazki ikon modów z `cdn.modrinth.com`. Cały ruch sieciowy obsługuje Rust,
  a strony zewnętrzne otwierane są tylko w przeglądarce systemowej i tylko z ustalonej listy.
- **Żadnych sekretów w kodzie**: w repozytorium nie ma client ID ani kluczy. Client ID nie jest sekretem; lokalne
  buildy mogą go wbudować z pliku `src-tauri/ms-client-id.txt`, który jest w `.gitignore` (w programie zapisany
  zakodowany, żeby nie był zwykłym tekstem).
- Launcher nie zawiera funkcji omijających zabezpieczenia ani dających przewagę na serwerach. Konta offline (alt) nie omijają
  weryfikacji: wymagają zalogowanego konta Microsoft z kupioną grą i nie dostają jego tokenu.

## Struktura

```
ui/                    interfejs (HTML/CSS/JS, bez bundlera)
src-tauri/src/
  commands.rs          komendy Tauri (granica UI ↔ Rust)
  config.rs eula.rs    ustawienia, potwierdzenie EULA
  net.rs download.rs   lista dozwolonych hostów, pobieranie z SHA-1
  paths.rs             bezpieczne ścieżki, domyślny katalog gry
  profiles.rs          profile: zapis, walidacja, duplikowanie, czas gry, usuwanie do kosza
  profile_files.rs     zawartość profilu: rozmiar, światy, kopie zapasowe .zip i ich przywracanie
  modrinth.rs mods.rs  API Modrinth, plan zależności, instalacja/aktualizacja/wyłączanie modów
  packs.rs             paczki zasobów i shadery z Modrinth (wersja gry, SHA-1 + SHA-512)
  screenshots.rs       galeria zrzutów ekranu: lista, miniatury JPEG z pamięcią podręczną, kosz
  updater.rs           aktualizacje launchera z GitHub Releases (podpis minisign)
  offline.rs           konta offline (alt): walidacja nazw, offline UUID
  torchy_mode.rs       Tryb Torchy: wbudowany mod Torchy Client + Fabric API dla profili Fabric 26.3
  mrpack.rs            import paczek Modrinth (.mrpack): walidacja, pobieranie, overrides
  profile_icon.rs      własne ikony profili: dekodowanie, kadrowanie, zapis PNG 128×128
  version_art.rs       grafiki wersji z ogłoszeń Mojang przerabiane na pixel-art (z pamięcią podręczną)
  auth/                OAuth PKCE, Xbox/XSTS, usługi Minecraft, keyring
  minecraft/           manifest, reguły, Java, instalacja, argumenty, start
  minecraft/loaders/   Fabric/Quilt (meta API), Forge/NeoForge (instalator + procesory), scalanie wersji
mod/                   Torchy Client: mod Fabric (Java) do Trybu Torchy, z testem w grze
docs/                  plan, instrukcja logowania, koncept graficzny (docs/concept)
```

Plik `.claude/launch.json` uruchamia statyczny podgląd `ui/` w przeglądarce (bez backendu). Służy wyłącznie do pracy nad wyglądem.

## Licencja

Kod jest publicznie dostępny do wglądu, ale nie jest udostępniony na licencji open source. Wszelkie prawa zastrzeżone.
