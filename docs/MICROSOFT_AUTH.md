# Logowanie Microsoft — co trzeba skonfigurować

Launcher **nie zawiera** żadnego identyfikatora aplikacji. Bez spełnienia dwóch warunków
poniżej logowanie nie zadziała, a launcher wyświetli komunikat zamiast udawać, że działa.

| Wymaganie | Kto je spełnia | Co się stanie bez niego |
|---|---|---|
| 1. Rejestracja aplikacji w Microsoft Entra (Azure) → *client ID* | Ty (konto Microsoft/Azure, bezpłatne) | Brak przycisku logowania, komunikat „Logowanie nieskonfigurowane” |
| 2. Zgoda Mojang na użycie Minecraft API dla tego *client ID* | Mojang/Microsoft po rozpatrzeniu wniosku | `api.minecraftservices.com` zwraca **403**. Launcher pokazuje komunikat z linkiem do formularza |

## 1. Rejestracja aplikacji (Microsoft Entra)

1. Wejdź na <https://entra.microsoft.com> (lub portal Azure) → **App registrations** → **New registration**.
2. **Name**: dowolna, np. `Torchy (dev)`.
3. **Supported account types**: *Personal Microsoft accounts only*. Wymagany jest tenant `consumers`, bo konta Minecraft to konta osobiste.
4. **Redirect URI**: platforma **Mobile and desktop applications**, wartość:
   ```
   http://localhost/callback
   ```
   Launcher nasłuchuje na losowym porcie (`http://localhost:<port>/callback`). Według dokumentacji Microsoft
   dla adresów `localhost` port jest ignorowany przy dopasowaniu (RFC 8252).
5. **Nie twórz client secret**. To aplikacja publiczna, która używa PKCE. Sekret w aplikacji desktopowej nie byłby bezpieczny.
6. Skopiuj **Application (client) ID** (format GUID).

Uprawnienia: launcher prosi o zakresy `XboxLive.signin offline_access`.
`offline_access` daje refresh token, dzięki któremu nie trzeba logować się przy każdym uruchomieniu.

## 2. Zgoda Mojang na Minecraft API

Nowe aplikacje muszą zostać dodane przez Mojang do listy dozwolonych, zanim mogą wywołać
`login_with_xbox`. Wniosek składa się przez formularz: <https://aka.ms/mce-reviewappid>.

> Uwaga: oficjalnej strony pomocy Mojang o tym procesie nie udało mi się pobrać (przekroczony limit czasu / 403).
> Adres formularza i zachowanie 403 potwierdzają Minecraft Wiki oraz wątki na Microsoft Q&A.
> Przed złożeniem wniosku sprawdź aktualne wymagania na help.minecraft.net.

## 3. Podanie client ID launcherowi

Kolejność pierwszeństwa:

1. **Settings → Konto Microsoft → Identyfikator aplikacji** (zapisywany w `settings.json`; to publiczny identyfikator, nie sekret),
2. zmienna środowiskowa przy uruchomieniu: `TORCHY_MS_CLIENT_ID=<guid>`,
3. identyfikator wbudowany przy kompilacji — najwygodniej: skopiuj `src-tauri/ms-client-id.example.txt` do
   `src-tauri/ms-client-id.txt` i wpisz swój GUID. `build.rs` wbuduje go w plik binarny, więc nie trzeba nic wpisywać
   w Settings ani ustawiać zmiennych. Plik jest w `.gitignore` i nie trafia do repozytorium (każdy, kto buduje Torchy,
   używa własnej rejestracji). Zamiast pliku można podać zmienną przy kompilacji: `TORCHY_MS_CLIENT_ID=<guid> cargo tauri build`.

W pliku binarnym ID jest zapisany zakodowany (XOR z kluczem losowanym przy każdej kompilacji), więc nie da się go
wyciągnąć zwykłym `strings`. To tylko utrudnienie, nie zabezpieczenie: ID jest publiczny, strona logowania Microsoft
pokazuje go w adresie (`client_id=…`), a zdeterminowana osoba odczyta go też z programu. Ochronę logowania zapewnia
PKCE, brak client secret i przekierowanie tylko na `localhost`, a nie ukrycie ID.

## Jak działa logowanie

```
Launcher ──otwiera przeglądarkę systemową──▶ login.microsoftonline.com/consumers/oauth2/v2.0/authorize
                                             (PKCE S256, state, prompt=select_account)
przeglądarka ──redirect──▶ http://localhost:<port>/callback?code=…&state=…   (nasłuch tylko na loopback)
launcher ──code + code_verifier──▶ …/oauth2/v2.0/token          → access token + refresh token
         ──RPS ticket──▶ user.auth.xboxlive.com/user/authenticate → token Xbox Live + userhash
         ──token XBL──▶ xsts.auth.xboxlive.com/xsts/authorize   (RelyingParty rp://api.minecraftservices.com/)
         ──XBL3.0──▶ api.minecraftservices.com/authentication/login_with_xbox → token Minecraft (ok. 24 h)
         ──Bearer──▶ api.minecraftservices.com/entitlements/mcstore   → czy konto ma Java Edition
         ──Bearer──▶ api.minecraftservices.com/minecraft/profile      → nazwa gracza + UUID
```

- **Hasło** wpisujesz tylko na stronie Microsoft. Launcher nie ma pola na hasło i go nie widzi.
- **Refresh token** trafia wyłącznie do magazynu sekretów systemu (Windows Credential Manager,
  macOS Keychain, Linux Secret Service). Nie ma zapasowego zapisu do pliku. Jeśli magazyn jest niedostępny,
  sesja działa tylko do zamknięcia launchera, a UI to wyraźnie pokazuje.
- **Token Minecraft** jest tylko w pamięci. Odświeżany jest automatycznie, gdy do wygaśnięcia zostaje mniej niż 10 minut.
  Własność gry sprawdzana jest przy każdym logowaniu i odświeżeniu.
- **Wylogowanie** usuwa refresh token z magazynu systemu. Microsoft nie udostępnia prostego unieważnienia
  tokenu dla kont osobistych. Zgodę aplikacji możesz cofnąć na <https://account.live.com/consent/Manage>.
- Wersja Minecraft wymaga tokenu w argumencie `--accessToken`, więc jest on widoczny na liście procesów
  w Twoim systemie (tak samo jak w innych launcherach). W logu launchera i w `latest-launch.log` token jest zastępowany przez `[UKRYTO]`.

## Obsługiwane błędy

| Sytuacja | Komunikat |
|---|---|
| Anulowanie / odmowa zgody w przeglądarce | „anulowano logowanie lub odmówiono zgody” |
| Brak odpowiedzi w przeglądarce przez 5 min | limit czasu logowania |
| Niezgodny `state` (możliwa próba podszycia) | odrzucenie odpowiedzi |
| `invalid_client` | błędna rejestracja aplikacji w Azure |
| Refresh token wygasł / unieważniony (`invalid_grant`) | „Sesja wygasła. Zaloguj się ponownie.” |
| XSTS `XErr` 2148916233 / 2148916235 / 2148916238 / 2148916236-7 / 2148916227 | brak profilu Xbox / kraj / konto dziecka / weryfikacja wieku / blokada |
| 403 z `login_with_xbox` | aplikacja niezatwierdzona przez Mojang (link do formularza) |
| Brak uprawnienia `product_minecraft`/`game_minecraft` | „To konto nie ma dostępu do Minecraft: Java Edition” — gra nie zostanie pobrana ani uruchomiona |
| Brak profilu Java (nazwy gracza) | prośba o utworzenie profilu na minecraft.net |

## Źródła

- Microsoft: przepływ authorization code z PKCE (v2.0) — <https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-auth-code-flow>
- Microsoft: zasady redirect URI, w tym ignorowanie portu dla localhost — <https://learn.microsoft.com/en-us/entra/identity-platform/reply-url>
- Sekwencja Xbox Live / XSTS / Minecraft services oraz kody `XErr`: Mojang nie publikuje jej poza procesem zatwierdzania aplikacji,
  dlatego oparłem się na Minecraft Wiki — <https://minecraft.wiki/w/Microsoft_authentication>.
  To jest źródło społecznościowe, nie oficjalne.
