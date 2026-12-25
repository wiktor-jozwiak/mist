<div align="center">

<img src="../img/logo.svg" alt="" width="104">

# Mist

**Eine Desktop-Shell und ein Wayland-Compositor für Linux, in Rust geschrieben und auf der CPU gezeichnet.**

[![CI](https://img.shields.io/github/actions/workflow/status/wiktor-jozwiak/mist/ci.yml?branch=main&style=flat-square&label=CI)](../../.github/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/wiktor-jozwiak/mist?style=flat-square&color=3b82f6)](https://github.com/wiktor-jozwiak/mist/releases)
[![Stars](https://img.shields.io/github/stars/wiktor-jozwiak/mist?style=flat-square&color=e2a03f)](https://github.com/wiktor-jozwiak/mist/stargazers)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-8d8590?style=flat-square)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-chat-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/4rRabwQTPE)
[![Discord](https://img.shields.io/badge/discord-support-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/KcJAmm2mjm)

[English](../../README.md) · [Polski](README.pl.md) · [Deutsch](README.de.md) ·
[Español](README.es.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

<br>

<img src="../img/desktop-en.webp" alt="Der Mist-Desktop: obere Leiste, Uhr, Wetter-, Bereitschafts- und Laufkarten, Dock" width="100%">

<table>
  <tr>
    <td align="center" width="33%"><h3>44 MB</h3><sub>Speicher der ganzen Shell im Leerlauf</sub></td>
    <td align="center" width="33%"><h3>0</h3><sub>OpenGL-Kontexte im Shell-Prozess</sub></td>
    <td align="center" width="33%"><h3>8 / s</h3><sub>Aufwachvorgänge im Leerlauf, ohne Polling</sub></td>
  </tr>
</table>

**[Rundgang](#rundgang) · [Was du bekommst](#was-du-bekommst) · [Warum es leicht ist](#warum-es-leicht-ist) · [mist-comp](#mist-comp) ·
[Installation](#installation) · [Tasten](#tasten-und-skripte) · [Entwicklung](#entwicklung)**

</div>

Mist besteht aus zwei Programmen, und jedes funktioniert ohne das andere:

| | Was es ist | Wo es läuft |
|---|---|---|
| **Die Shell** (`mist-ui`, `mist-wall`) | Leiste, Dock, Dynamic Island, Desktop-Widgets, Suche, Kontrollzentrum, Benachrichtigungen, Sperrbildschirm, Polkit-Agent, in einem Prozess; dazu ein Dateimanager, ein Videoplayer und zehn kleine Apps | Hyprland, mist-comp oder [ein Fenster](#2-in-einem-fenster-ausprobieren) auf dem Desktop, den du schon benutzt |
| **Der Compositor** ([`mist-comp`](#mist-comp)) | ein Wayland-Compositor auf Smithay, mit eigenem Anmeldebildschirm | eine eigene Sitzung, neben Hyprland |

Das Aussehen lehnt sich bewusst an macOS an; darunter ist es ein Linux-Desktop.

> [!NOTE]
> Mist ist der tägliche Desktop einer Person (Arch / CachyOS, zwei Monitore, NVIDIA). Es ist öffentlich, weil
> es funktioniert, nicht weil es fertig ist: Rechne damit, Code zu lesen.

## Schnellstart

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
mist-try
```

Der ganze Desktop in einem Fenster auf deinem jetzigen; Fenster zu, und nichts bleibt zurück. Arch-Paket und Abhängigkeiten: [Installation](#installation).

## Neu in 0.6.0

- **Zehn neue Apps:** Fotos, Dokumente, Markierung, Notizen, Uhr, Rechner, Systemmonitor, Speicherbelegung, Rekorder, Spiegel.
- **Eigener Desktop und Sperrbildschirm:** freie Anordnung, je zehn fertige Stile, Live-Vorschau mit Rückgängig.
- **Einstellungen neu gebaut:** jede Seite in der Seitenleiste, und die Suche öffnet die Seite an der richtigen Zeile.
- **Ruhigere Leiste und Island:** Symbole erscheinen, wenn sie wichtig sind, und nichts wiederholt die Desktop-Uhr.

Alles Weitere: [CHANGELOG.md](../../CHANGELOG.md) (Englisch).

## Rundgang

### Der Desktop

<div align="center">

<img src="../img/island.webp" alt="Dynamic Island: eine Benachrichtigung, die Lautstärke, gleich Regen, der nächste Termin" width="100%">

<sub>Dynamic Island: Medien, Timer, Anrufe, Benachrichtigungen, Lautstärke, Regen in der nächsten Stunde, der nächste Termin</sub>

</div>

- **Leiste und Dock:** aktive App, System-Tray, Netzwerk und Ton; Bluetooth, Telefon und Systemlast nur dann, wenn
  sie wichtig sind. Angeheftete und laufende Apps mit Vergrößerung und Live-Vorschau der Fenster.
- **Uhr und Glaskarten:** Wetter, Garmin-Readiness, Laufen, Musik, Kalender, System, Weltzeituhren, Notizen mit
  Aufgaben, Sonne und Mond, Fotorahmen, Akkus der Geräte. Die Garmin-Karten zeigen deine Garmin-Connect-Daten aus
  einer lokalen SQLite-Datei und bleiben verborgen, bis du dich einmal anmeldest ([Anleitung](../guides/garmin.md)).
- **Eigene Anordnung:** bis zu 8 Karten, in einer Reihe oder frei platziert, zehn fertige Stile oder eigene Farben,
  Ecken, Schatten und Schrift der Uhr. Ganze Desktops lassen sich als Sets speichern.
- **Island:** Ein Klick auf die Pille öffnet ihre Karte, ein zweiter schließt sie. Sie zählt bis zum nächsten Termin
  herunter und zeigt, wie lange eine Bildschirmaufnahme läuft (Klick beendet sie). Ein Fehler in einer
  Konfigurationsdatei wird dort gemeldet, mit Zeile und Spalte.

### Wetter und Live-Hintergründe

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/weather.webp" alt="Die Wetterkarte im Regen über ihrem Live-Himmel" width="100%"><br><sub>Der Himmel der Wetterkarte folgt dem Wetter und der Stunde, auf die du zeigst</sub></td>
    <td width="50%" align="center"><img src="../img/wallpaper.webp" alt="Ein Wal über den Wolken, ein Live-Hintergrund" width="100%"><br><sub>Live-Hintergründe in GLSL, Fotos oder der Himmel des aktuellen Wetters</sub></td>
  </tr>
</table>

<img src="../img/wallpapers.webp" alt="Neun Live-Hintergründe: Ozean bei Sonnenuntergang, Schloss über den Wolken, Wal, Fuchs und Polarlicht, Koiteich, Sakura, Schwarzes Loch, Synthwave, Pilzdorf" width="100%">

46 Live-Szenen: Landschaften, Märchen und Nachtszenen. Manche folgen der echten Sonne, dem Mond und dem Wetter.
Kompiliert wird nur die sichtbare Szene, gezeichnet mit niedriger GPU-Priorität, damit Fenster nicht warten müssen.
Das [Wetter](https://open-meteo.com) kommt von Open-Meteo, ohne Konto.

### Panels

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/panels/start.webp" alt="Start: Suchfeld, Lieblings-Apps, der heutige Kalender, das Telefon" width="100%"><br><sub><b>Start</b>: Apps, Dateien, Befehle, der heutige Tag und das Telefon</sub></td>
    <td width="50%" align="center"><img src="../img/panels/spotlight.webp" alt="Spotlight beantwortet 128*42" width="100%"><br><sub><b>Spotlight</b>: Apps, Dateien, Rechnen, Einheiten, Zeitzonen, Emoji, Web</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../img/panels/control.webp" alt="Kontrollzentrum" width="100%"><br><sub><b>Kontrollzentrum</b>: Netzwerk, Bluetooth, Telefon, Ton, Nachtlicht</sub></td>
    <td align="center"><img src="../img/panels/calendar.webp" alt="Kalender" width="100%"><br><sub><b>Kalender</b>: Monat, Agenda, neue Termine</sub></td>
  </tr>
</table>

Außerdem: App-Umschalter, Benachrichtigungszentrale, Zwischenablage-Verlauf, Emoji-Auswahl, Sitzungsmenü,
Fensteranordnung wie in Windows 11 (`Super + Z`), Sperrbildschirm über PAM mit eigenem Hintergrund und Aufbau und Screenshots auf eingefrorenem
Bildschirm mit OCR und Farbpipette.

### Apps

<table>
  <tr>
    <td width="33%" align="center"><img src="../img/panels/files.webp" alt="Mist Files: ein Ordner in der Detailansicht" width="100%"><br><sub><b>Mist Files</b>: Tabs, Vorschau, smarte Suche, USB-Laufwerke; auch der Dateidialog jeder App</sub></td>
    <td width="33%" align="center"><img src="../img/panels/player.webp" alt="Mist Player: die Bedienelemente über einem Video" width="100%"><br><sub><b>Mist Player</b> mit libmpv: Kapitel, Spuren, MPRIS, Bild-in-Bild</sub></td>
    <td width="33%" align="center"><img src="../img/panels/settings.webp" alt="Einstellungen, die Seite Desktop und Widgets mit Live-Vorschau" width="100%"><br><sub><b>Einstellungen</b>: alle Optionen in einem Fenster, sofort angewendet, mit Live-Vorschau des Desktops</sub></td>
  </tr>
</table>

<div align="center">

<img src="../img/apps.webp" alt="Sechs der kleinen Apps: Fotos, Markierung, Dokumente, Notizen, Uhr und Rechner" width="100%">

<sub>Sechs der zehn kleinen Apps; die übrigen sind Systemmonitor, Speicherbelegung, Rekorder und Spiegel</sub>

</div>

### Themes

<img src="../img/themes.webp" alt="Das Einstellungsfenster in den sieben mitgelieferten Themes" width="100%">

Mist, Catppuccin, Nord, Gruvbox, Tokyo Night, Rosé Pine, Dracula oder eine eigene JSON-Datei. Glas, Fenster und Akzent wechseln live, in der Shell und in den Apps.

<div align="center">

<a href="https://youtu.be/mwisDtz0Yd0"><img src="../img/demo-poster.webp" alt="Mist demo video (40 s)" width="720"></a>

<sub>40-s-Demo einer früheren Version, aufgenommen in einer <code>mist-comp</code>-Sitzung ohne Monitor, mit Demodaten · <a href="https://github.com/user-attachments/assets/ed8137a5-daf5-488e-8515-686aa54e6e07">MP4</a></sub>

</div>

## Was du bekommst

Mist ersetzt den üblichen Stapel einzelner Programme:

| Statt | Mist hat |
|---|---|
| Benachrichtigungsdienst, Polkit-Agent, Sperrprogramm, Leerlaufdienst | alle vier in der Shell |
| Dateimanager, Videoplayer, Einstellungs-App | Mist Files, Mist Player, Einstellungen |
| Bildbetrachter, PDF-Reader, Screenshot-Editor | Fotos, Dokumente (braucht poppler), Markierung |
| Taschenrechner, Systemmonitor | Rechner, Systemmonitor |
| Texteditor, Uhr mit Weckern, Speicherplatz-Analyse | Notizen, Uhr, Speicherbelegung |
| Diktiergerät, Webcam-App | Rekorder, Spiegel |
| `pavucontrol` für Anschlüsse und Geräteprofile | die Tonseite im Kontrollzentrum |
| Bluetooth-Agent | Koppeln mit PIN oder Code in einem Dialog (Tastaturen, Telefone, ältere Headsets) |
| USB-Automounter | USB-Sticks, SD-Karten und Platten in Files: Klick bindet ein, Knopf wirft aus (verschlüsselte noch nicht) |
| Telefon-Begleiter | KDE Connect: Akku, Benachrichtigungen, SMS, Kontakte, Anrufe in der Island (ADB als Ersatz) |
| Aktualisieren von Hand | Einstellungen > Updates installiert ein neues Release, prüft es und macht es bei Fehlern rückgängig (ab 0.5.0) |

Die Oberfläche spricht **Deutsch, Englisch, Polnisch, Spanisch und Französisch**, nach `$LANG` oder der Wahl in
den Einstellungen. Eine Sprache ist eine JSON-Datei in [native/assets/i18n](../../native/assets/i18n).

## Warum es leicht ist

Angefangen hat Mist als Quickshell-Konfiguration mit 428 MB und 9,5 % CPU im Leerlauf. Es wurde Fläche für
Fläche nach drei Regeln neu geschrieben:

- **Auf der CPU zeichnen.** `mist-ui` malt `wl_shm`-Puffer mit [tiny-skia] und [swash] und zeichnet nur neu,
  was sich geändert hat. Auf NVIDIA kostet jeder OpenGL-Kontext 100 bis 160 MB vor dem ersten Pixel; `mist-ui`
  hat keinen.
- **Auf Ereignisse warten.** Der Zustand kommt aus dem Compositor-Socket, D-Bus, `pactl subscribe` und
  inotify, und verdeckte Flächen arbeiten nicht. Die Shell wacht im Leerlauf 8-mal pro Sekunde auf.
- **Ein GPU-Prozess, nur solange er etwas zeigt.** `mist-wall` zeichnet Live-Hintergründe, den Himmel der
  Wetterkarte und die Hintergrundgalerie. Mit einem Foto als Hintergrund und ohne diese beendet er sich, und
  `mist-ui` zeichnet das Foto.

<p align="center"><img src="../img/memory.svg" alt="Speicher im Leerlauf (PSS), jede Shell allein, von swaybar mit 6 MB bis Noctalia mit 192 MB: Mist mit Foto-Hintergrund 44 MB, Mist mit Live-Hintergrund 144 MB" width="100%"></p>

<details>
<summary><b>Die Zahlen</b>: Shells und Compositoren, gleich gemessen</summary>

<br>

**Shells.** Jede allein in einem frischen headless sway auf der GPU (RTX 4060, zwei 1080p-Ausgänge), mit der
Konfiguration aus ihrem Paket; 3 Läufe, Median, November 2026, Mist 0.3 ([bench/shells.sh](../../bench/shells.sh)). *Leerlauf*: eine
Minute passiert nichts. *Aktiv*: alle 2 s ein Arbeitsflächenwechsel, alle 6 s ein neues Fenster, alle 10 s
eine Benachrichtigung. CPU in % eines Kerns.

| Shell | Was sie zeichnet | Speicher (PSS) | GPU-Speicher | CPU Leerlauf | CPU aktiv |
|---|---|---|---|---|---|
| swaybar (sway 1.12) | Leiste | 6 MB | – | 0 % | 0,03 % |
| Waybar 0.15 | Leiste | 34 MB | – | 0,03 % | 0,38 % |
| **Mist, Foto-Hintergrund** | Leiste, Dock, Island, Desktop-Widgets, Benachrichtigungen, Hintergrund | **44 MB** | – | 0,14 % | 0,66 % |
| nwg-panel 0.12 | Leiste | 59 MB | – | 0,09 % | 0,23 % |
| **Mist, Live-Hintergrund** | all das, der Hintergrund eine Live-Szene in GLSL | 144 MB | 50 MiB | 0,79 % | 1,34 % |
| Ironbar 0.19 | Leiste | 158 MB | 9 MiB | 0,35 % | 0,42 % |
| Quickshell 0.3, ein leeres `PanelWindow` | eine leere Leiste | 161 MB | 6 MiB | 0 % | 0 % |
| Noctalia 5.4 | Leiste, Foto-Hintergrund (und ihr Einrichtungsdialog) | 192 MB | 60 MiB | 0,10 % | 4,01 % |

**Compositoren.** Headless auf derselben GPU, 1920×1080 60 Hz, 5 Läufe
([bench/compositors.sh](../../bench/compositors.sh)). Ohne etwas auf dem Bildschirm brauchen alle 0 % CPU.

| Compositor | Speicher (PSS) | CPU, ein Client, der jedes Bild auf der CPU zeichnet | CPU, ein OpenGL-Client im Vollbild | CPU pro OpenGL-Bild |
|---|---|---|---|---|
| **mist-comp** | 128 MB | **2,2 %** | 1,5 % | 0,25 ms |
| weston 15 | 129 MB | 3,3 % | **0,8 %** | **0,13 ms** |
| labwc 0.20 | 137 MB | 8,1 % | 8,9 % | 1,5 ms |
| sway 1.12 | 129 MB | 33,6 % | 8,3 % | 1,4 ms |

Hyprland und niri haben keinen headless-Modus, den ein Skript starten kann, und fehlen deshalb in der Tabelle.
Methode, jeder Lauf, Aufwachvorgänge, Zahlen pro Prozess und die früheren Messungen in der echten Sitzung:
[docs/BENCHMARKS.md](../BENCHMARKS.md).

</details>

## mist-comp

Mists eigener Wayland-Compositor, rund 15 000 Zeilen Rust auf [Smithay], mit Anmeldebildschirm. Er startet
dieselbe Shell und beantwortet genug von Hyprlands IPC, dass `hyprctl` und Mists Skripte unverändert
funktionieren. Er ist experimentell und neben Hyprland die tägliche Sitzung des Autors.

- **Fenster:** Mist-Titelleisten oder die der App, runde Ecken und Schatten, Glasunschärfe unter
  durchscheinenden Fenstern und Panels, Overview (`Super + O`), eine Lupe, Arbeitsflächenwechsel, der den
  Fingern folgt, Win + D zeigt den Desktop.
- **Spart sich, was er auslassen kann:** Ein Monitor zeichnet nur neu, wenn sich darauf etwas geändert hat;
  das Glas wird nur neu weichgezeichnet, wenn sich dahinter etwas bewegt hat; eine Mausbewegung betrifft nur den Monitor, auf dem sie stattfindet; ein verdecktes Fenster bekommt
  ein Bild pro Sekunde statt sechzig.
- **Sitzung:** DRM / KMS über logind, Hotplug, VRR, Explicit Sync, XWayland, Bildschirmfreigabe über das Portal,
  etwa 45 Protokolle. Nach einem Absturz kommen die Fenster auf ihre Arbeitsflächen zurück;
  `mist-session restart` lädt eine neue Version ohne Abmelden.
- **Getestet:** mehr als 80 verschachtelte Tests mit Headless-Backend, in der CI auf dem Software-Renderer.

Noch nicht da: Kacheln, Tearing-Steuerung, geprüftes Direct Scan-out auf NVIDIA. Konfiguration:
[docs/CONFIG.md](../CONFIG.md#compconf-outputs-mist-comp-only); `mist-comp migrate` übernimmt eine Hyprland-Konfiguration.

## Installation

### 1. Holen

Arch: [packaging/arch/PKGBUILD](../../packaging/arch/PKGBUILD) baut `mist-shell-git`.

```bash
git clone https://github.com/wiktor-jozwiak/mist && cd mist/packaging/arch && makepkg -si
```

Überall sonst aus einem Klon. Das erste Skript baut `mistd` (die Backends), das zweite legt `mist-ui-bin`,
`mist-wall-bin`, `mist-comp` und `mist-try` nach `~/.local/bin`:

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
```

```bash
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
```

Fertige Binärdateien hängen an jedem [Release](https://github.com/wiktor-jozwiak/mist/releases).

Aktualisieren: Einstellungen > Updates oder `scripts/update.sh install <version>` (ab 0.5.0). Ein Checkout mit lokalen Änderungen wird nie angefasst.

<details>
<summary>Abhängigkeiten</summary>

<br>

**Bauen:** `rust`, `pkgconf`, `libxkbcommon`, `pam`, `wayland`, `mesa`; für `mist-comp` zusätzlich `libinput`,
`libseat`, `libdrm`, `systemd-libs`.

**Laufzeit:** `pipewire-pulse`, `wireplumber`, `networkmanager`, `wl-clipboard`, `grim`, `slurp`, `polkit`,
`noto-fonts`, `noto-fonts-emoji`. Optional: `ddcutil` (Monitorhelligkeit), `kdeconnect` oder `android-tools` (Telefon), `bluez` und `bluez-utils` (Bluetooth), `udisks2` (USB-Laufwerke). Was jedes davon einschaltet: [docs/CONFIG.md](../CONFIG.md#optional-integrations).

**Schrift:** Die Oberfläche ist für SF Pro gezeichnet, die Mist nicht mitliefern darf. Ohne sie nimmt Mist
Inter, dann Noto Sans.

</details>

### 2. In einem Fenster ausprobieren

```bash
mist-try
```

Der ganze Desktop (sein Compositor, Leiste, Dock, Island, Widgets) in einem Fenster unter Hyprland, Sway,
GNOME oder KDE. Er hat ein eigenes Laufzeitverzeichnis und einen eigenen D-Bus-Sitzungsbus, deine
Benachrichtigungen, Systemablage und dein Polkit-Agent bleiben also, wo sie sind; Fenster zu, und er ist weg.
Optionen: `MIST_TRY_SIZE=1600x1000`, `MIST_TRY_KEYBOARD=de`, `MIST_THEME=nord`.

### 3. Zu deinem Desktop machen

- **Unter Hyprland:** [examples/hyprland/mist.lua](../../examples/hyprland/mist.lua) in die eigene Konfiguration
  laden und andere Leisten, Benachrichtigungsdienste und Polkit-Agenten entfernen.
- **Unter mist-comp:** `native/mist-comp/session/install-session.sh --greeter` fügt dem Anmeldebildschirm eine
  Mist-Sitzung hinzu; Hyprland bleibt.

## Tasten und Skripte

| Taste | Aktion | | Taste | Aktion |
|---|---|---|---|---|
| `Super` | Start | | `Super + A` | Mitteilungszentrale |
| `Super + Space` | Spotlight | | `Super + V` | Zwischenablage |
| `Super + Tab` | App-Umschalter | | `Super + .` | Emoji |
| `Super + I` | Kontrollzentrum | | `Super + L` | Sperren |
| `Super + Shift + S` | Bildschirmfoto | | Rechtsklick auf den Desktop | Einstellungen |

Alles ist skriptbar: `mist-ui-bin msg mist toggle spotlight`, `mist-ui-bin msg ui stats`. Die Einstellungen
liegen in `~/.config/mist/`, jede Datei ist in [docs/CONFIG.md](../CONFIG.md) beschrieben; das Log ist
`~/.cache/mist/ui.log`.

## Entwicklung

```bash
cd native && cargo build --release && cargo test --release
```

Jede Fläche lässt sich offscreen rendern, Änderungen sind also prüfbar, ohne die laufende Sitzung anzufassen:
`mist-ui-bin --pane-png spotlight 1920 1080 out.png`, `mist-ui-bin --desk-png dir`,
`mist-wall-bin --png out.ppm dunes 1920 1080` (braucht ein Wayland-Display). `native/mist-comp/tests/run-all.sh` führt die Compositor-Tests
in einem verschachtelten Fenster aus. Mehr in [native/README.md](../../native/README.md) und
[CONTRIBUTING.md](../../CONTRIBUTING.md).

Die Bilder auf dieser Seite stammen aus denselben Offscreen-Renderings, mit Demodaten: `docs/img/hero.sh`,
`docs/img/panels.sh`, `docs/img/gifs.sh`, `docs/img/wallpapers.sh`.

| Pfad | Inhalt |
|---|---|
| `native/mist-ui` | alle Flächen der Shell |
| `native/mist-wall` | der GPU-Prozess für Hintergründe |
| `native/mist-comp` | Compositor, Sitzung und Anmeldebildschirm |
| `scripts/mistd` | Backends: Systemwerte, Telefon, Anrufe, Zwischenablage, Garmin-Synchronisierung |
| `shaders/` | Shader für Hintergründe und Himmel |
| `bench/` | die Messwerkzeuge und ihre Ergebnisse |
| Tag `legacy-qml` | die ursprüngliche Quickshell-Version |

## Community

Fragen, Fehlerberichte, Ideen oder Bilder deines Setups: komm auf den [Mist-Support-Server bei Discord](https://discord.gg/KcJAmm2mjm).

## Sterne-Verlauf

<a href="https://star-history.com/#wiktor-jozwiak/mist&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date&theme=dark">
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date">
    <img alt="Sterne-Verlauf von wiktor-jozwiak/mist" src="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date" width="100%">
  </picture>
</a>

## Dank

Gebaut auf [Smithay], [smithay-client-toolkit], [tiny-skia], [swash], [resvg], [zbus] und [Tabler Icons].
Die erste Version lief auf [Quickshell], mit [Noctalia] als Vorbild.
KI-Programmierassistenten helfen bei der Entwicklung.

<sub>Mist steht in keiner Verbindung zu Apple. macOS, Dynamic Island, Spotlight und SF Pro sind Marken von Apple Inc.
und werden hier nur genannt, um die Inspiration zu beschreiben.</sub>

[GPL-3.0](../../LICENSE)

[tiny-skia]: https://github.com/linebender/tiny-skia
[swash]: https://github.com/dfrg/swash
[resvg]: https://github.com/linebender/resvg
[zbus]: https://github.com/dbus2/zbus
[Smithay]: https://github.com/Smithay/smithay
[smithay-client-toolkit]: https://github.com/Smithay/client-toolkit
[Tabler Icons]: https://tabler.io/icons
[Quickshell]: https://quickshell.org
[Noctalia]: https://github.com/noctalia-dev/noctalia
