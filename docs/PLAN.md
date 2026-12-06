# Torchy — plan implementacji

## Stos

- **Rust** (logika: sieć, pliki, logowanie, uruchamianie procesu gry)
- **Tauri 2** (stabilna gałąź; Tauri 3 jest w fazie alfa) — okno + WebView
- **Interfejs**: czysty HTML/CSS/JS bez bundlera (brak zależności npm), komunikacja wyłącznie przez `invoke`/eventy Tauri.
  WebView nie łączy się z internetem (ścisłe CSP) — cały ruch sieciowy wykonuje Rust.

Stos spełnia wymagania (wieloplatformowość, magazyn sekretów systemu, przeglądarka systemowa), więc nie proponuję zmian.

## Struktura

```
Project craft/
├─ README.md                    instrukcje uruchomienia / budowania / konfiguracji
├─ docs/
│  ├─ PLAN.md                   ten plik
│  ├─ ROADMAP.md                plan dalszych prac (priorytety)
│  └─ MICROSOFT_AUTH.md         rejestracja aplikacji Azure + zgoda Mojang
├─ ui/                          frontend (frontendDist Tauri)
│  ├─ index.html
│  ├─ styles.css
│  └─ js/
│     ├─ api.js                 cienka warstwa nad invoke/listen
│     ├─ app.js                 nawigacja, stan, widoki
│     ├─ profile-dialog.js      tworzenie/edycja profilu
│     ├─ profile-view.js        strona profilu (statystyki, światy, kopie)
│     ├─ menu.js                menu podręczne (foldery, profil, konto)
│     ├─ icons.js               wspólny zestaw ikon SVG (zamiast emoji)
│     ├─ art.js                 generowane pikselowe okładki wersji
│     ├─ mods-view.js           mody profilu (Modrinth)
│     ├─ pack-import.js         import paczki .mrpack (okno podglądu)
│     ├─ profile-icons.js       własne ikony profili (wybór, podgląd, usuwanie)
│     ├─ version-art.js         grafiki wersji z ogłoszeń Mojang (kolejka, zamiana w miejscu)
│     └─ dialogs.js             modal EULA, focus trap
└─ src-tauri/
   ├─ Cargo.toml, build.rs, tauri.conf.json
   ├─ capabilities/default.json
   ├─ icons/
   └─ src/
      ├─ main.rs / lib.rs       start aplikacji, rejestracja komend
      ├─ error.rs               jeden typ błędu, serializowany do UI
      ├─ state.rs               stan współdzielony (sesja, flagi zajętości)
      ├─ commands.rs            komendy Tauri (granica UI ↔ Rust, walidacja)
      ├─ config.rs              ustawienia (JSON w katalogu konfiguracyjnym)
      ├─ eula.rs                potwierdzenie EULA (tylko flaga + data)
      ├─ profiles.rs            profile (instancje)
      ├─ profile_files.rs       światy, kopie zapasowe (tworzenie, przywracanie), rozmiar profilu
      ├─ mrpack.rs              import paczek Modrinth (.mrpack)
      ├─ profile_icon.rs        własne ikony profili (PNG/JPG/WebP/GIF → PNG 128×128)
      ├─ version_art.rs         grafiki z ogłoszeń aktualizacji Mojang → pixel-art
      ├─ modrinth.rs, mods.rs   mody z Modrinth i zależności
      ├─ net.rs                 klient HTTP + lista dozwolonych hostów
      ├─ download.rs            pobieranie z weryfikacją SHA-1, zapis atomowy
      ├─ paths.rs               bezpieczne łączenie ścieżek (anty path traversal)
      ├─ auth/
      │  ├─ oauth.rs            Authorization Code + PKCE, loopback, przeglądarka systemowa
      │  ├─ xbox.rs             Xbox Live user token + XSTS
      │  ├─ services.rs         login_with_xbox, entitlements, profil
      │  ├─ store.rs            refresh token w keyring systemu
      │  └─ mod.rs              orkiestracja logowania / odświeżania / wylogowania
      └─ minecraft/
         ├─ manifest.rs         manifest wersji + JSON wersji (typy serde)
         ├─ rules.rs            reguły OS/arch/features
         ├─ java.rs             oficjalne środowisko Java od Mojang
         ├─ loaders/            Fabric, Quilt, Forge, NeoForge
         ├─ install.rs          klient, biblioteki, natywne, assety, logging
         ├─ args.rs             składanie argumentów JVM/gry
         └─ launch.rs           start procesu, log (z cenzurą tokenu)
```

## Kolejność prac

1. Ustawienia + EULA + bezpieczne ścieżki.
2. Sieć z listą dozwolonych hostów, pobieranie z sumami SHA-1, postęp jako eventy.
3. Manifest wersji, instalacja wersji (jar, biblioteki, natywne, assety, Java).
4. Logowanie Microsoft (PKCE + loopback), Xbox/XSTS, Minecraft, sprawdzenie własności, keyring.
5. Składanie argumentów i uruchomienie, log z cenzurą tokenu.
6. Interfejs: górny pasek, ekran startowy (wersje + Singleplayer), profile, Settings, demo Cosmetics (Multiplayer usunięty).
7. Kompilacja, testy jednostkowe (reguły, ścieżki, argumenty, PKCE), README.
