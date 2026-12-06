# Torchy — plan dalszych prac

Stan na grudzień 2026. Kolejność to priorytet: najpierw rzeczy blokujące pierwsze wydanie, potem wygoda, na końcu
większe funkcje. Zasady z README (bezpieczeństwo i prywatność) obowiązują w każdym punkcie: oficjalne źródła i sumy
kontrolne, brak gry bez kupionej Javy (konta offline tylko po zalogowaniu kontem z grą), żadnych cudzych client ID ani tokenów, tokeny tylko w magazynie sekretów systemu.

## Już zrobione

- Jeden zestaw ikon SVG (`ui/js/icons.js`) zamiast emoji, więc wyglądają tak samo na Windows, macOS i Linux.
- Górna nawigacja na podstronach (Start / Profile / Ustawienia) z zaznaczeniem bieżącej sekcji.
- Log uruchomienia i postęp przeniesione do szuflady otwieranej przyciskiem **Log** na pasku statusu (Esc zamyka,
  przy błędzie otwiera się sam). Wcześniej był schowany pod listą profili.
- Strona profilu: nazwa tylko w banerze (bez dublowania w nagłówku).
- Pasek „Zapisz ustawienia” przykleja się do dołu tylko przy niezapisanych zmianach i ma pełne tło (nie zasłania treści).
- **Nowy układ**: górny pasek na każdym ekranie, panel GRAJ obok kafelków wersji (PLAY z wersją, profilem i modloaderem, wybór podwersji i profilu, ⋯ do profili danej wersji), układ skaluje się do dużych rozdzielczości, równe kafelki modloaderów
  z oficjalnymi logo, animacje (z poszanowaniem „ogranicz ruch”).
- **Import `.mrpack`** (Profile → Importuj .mrpack): podgląd paczki, pliki opcjonalne, pobieranie tylko z cdn.modrinth.com
  z weryfikacją SHA-1 i SHA-512, bezpieczne overrides, potwierdzenie dla niesprawdzalnych plików .jar.
- **Przywracanie kopii świata** (strona profilu → Światy → Przywróć): zawsze do nowego folderu, archiwum sprawdzane
  przed rozpakowaniem (path traversal, symlinki, brak `level.dat`, limit rozmiaru), gra musi być zamknięta.
- **Grafiki wersji z ogłoszeń Mojang** (launchercontent.mojang.com) przerabiane na pixel-art, z wyłącznikiem w Ustawieniach.
- **Własne ikony profili** z pliku (obraz dekodowany i zapisywany od nowa jako PNG 128×128).
- Przełącznik włącz/wyłącz przy modach, menu z ikonami i wyróżnionym „Usuń”, szersze listy rozwijane, krótsze opisy.
- **Paczki zasobów i shadery z Modrinth** (strona profilu → Dodatki), **galeria zrzutów ekranu**, **powiadomienia
  systemowe** w tle, **skróty klawiszowe** z listą w Ustawieniach, **nocne okładki** wersji i profili.
- **Tryb Torchy**: mod Torchy Client 2.0 (Fabric 26.3) wbudowany w launcher, instalowany do profili Fabric 26.3
  razem z Fabric API; menu modów, HUD, minimapa terenu, celownik, FPS Boost, edytor HUD.
- **Wydanie 0.2.0** przez workflow Release (instalatory dla 3 systemów, podpisany `latest.json` dla aktualizatora).
- **Anulowanie pobierania** (panel PLAY i log): niedokończone pliki usuwane, sprawdzone zostają.
- **Ikona aplikacji** z pochodnią (komplet rozmiarów, `.ico` i `.icns`).

## P0 — przed pierwszym wydaniem

| Zadanie | Dlaczego | Uwagi |
|---|---|---|
| Test end-to-end z zatwierdzonym client ID | Logowanie, własność gry i uruchomienie są sprawdzone tylko testami i makietą IPC | Wymaga rejestracji w Entra i zgody Mojang (docs/MICROSOFT_AUTH.md) |
| Testy na Windows i macOS | Do tej pory budowane i testowane na Linuksie | Ścieżki, magazyn sekretów (Credential Manager / Keychain), Java od Mojang dla każdego systemu, Forge/NeoForge |
| Instalatory `cargo tauri build` + podpis kodu | Bez podpisu SmartScreen i Gatekeeper blokują aplikację | Certyfikat Authenticode (Windows), Developer ID + notaryzacja (macOS), AppImage/deb/rpm (Linux) |
| CI (GitHub Actions) | Testy i `cargo clippy` przy każdym commicie na 3 systemach | Bez sekretów w repozytorium |

## P1 — wygoda i porządek

- **Eksport profilu do `.mrpack`**: lista modów zainstalowanych z Modrinth (adresy CDN + sumy SHA-1/SHA-512) i wybrane
  foldery (`config`, `resourcepacks`…) jako `overrides/`, bez światów i danych konta.
- **Lista serwerów** (demo Multiplayer zostało usunięte; wróci tylko z prawdziwymi danymi): odczyt `servers.dat` profilu (lokalny plik NBT) i opcjonalnie ping
  serwera (Server List Ping), bez własnych usług i bez wysyłania danych gdzie indziej.
- **Podgląd skórki** na stronie konta: tekstura z oficjalnego profilu Minecraft (`textures.minecraft.net`),
  wymaga dopisania tego hosta do CSP. Zmiana skórki pozostaje na minecraft.net.
- **Sprzątanie miejsca**: lista nieużywanych wersji, bibliotek i instalatorów modloaderów z rozmiarem i usuwaniem do kosza.
- **Spójny język interfejsu**: dziś mieszanka PL/EN (menu główne po angielsku jak na projekcie). Docelowo pliki
  tłumaczeń PL i EN oraz wybór języka w Ustawieniach.

## P2 — większe funkcje

- **Torchy Client na więcej wersji**: dziś tylko Fabric 26.3. Kolejne wersje gry (osobne buildy moda) i opcjonalnie
  Sodium z Modrinth dla wydajności. Nadal bez nieuczciwej przewagi (żadnych X-ray, radarów graczy, autoclickerów).
- **CurseForge**: wymaga klucza API od CurseForge. Klucza nie można wpisać w kod; potrzebny własny serwer pośredniczący
  albo klucz wpisywany przez użytkownika. Pobieranie tylko plików, które autor pozwolił udostępniać przez API.
- **Kilka kont Microsoft** z przełączaniem (każde konto osobno w magazynie sekretów).
- **Kilka gier naraz** (osobne procesy i logi dla profili).
- **Zarządzanie Javą** per profil: lista zainstalowanych środowisk Mojang, ręczne pobranie innej wersji.
- **Motywy okładek** z podglądem na żywo i własnym kolorem akcentu.

## Poza zakresem (świadomie)

- Gra bez kupionej Javy Edition, omijanie logowania lub weryfikacji własności. (Konta offline/alt są dozwolone tylko
  na zalogowanym koncie Microsoft, które ma grę — sprawdzane przy każdym uruchomieniu.)
- Używanie client ID innych launcherów albo odczyt ich tokenów.
- Kosmetyki i funkcje dające przewagę w grze; Cosmetics zostaje demonstracją, dopóki nie ma własnego serwera
  i jasnych zasad.
- Mody spoza oficjalnych serwerów Modrinth (i ewentualnie CurseForge) bez weryfikacji sum.
