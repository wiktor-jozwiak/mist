<div align="center">

<img src="docs/img/logo.svg" alt="" width="104">

# Mist

**A Wayland desktop shell and compositor for Linux, written in Rust and drawn on the CPU.**

[![CI](https://img.shields.io/github/actions/workflow/status/wiktor-jozwiak/mist/ci.yml?branch=main&style=flat-square&label=CI)](.github/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/wiktor-jozwiak/mist?style=flat-square&color=3b82f6)](https://github.com/wiktor-jozwiak/mist/releases)
[![Stars](https://img.shields.io/github/stars/wiktor-jozwiak/mist?style=flat-square&color=e2a03f)](https://github.com/wiktor-jozwiak/mist/stargazers)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-8d8590?style=flat-square)](LICENSE)
[![Discord](https://img.shields.io/badge/discord-chat-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/4rRabwQTPE)
[![Discord](https://img.shields.io/badge/discord-support-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/KcJAmm2mjm)

[English](README.md) · [Polski](docs/i18n/README.pl.md) · [Deutsch](docs/i18n/README.de.md) ·
[Español](docs/i18n/README.es.md) · [简体中文](docs/i18n/README.zh-CN.md) · [日本語](docs/i18n/README.ja.md)

<br>

<img src="docs/img/desktop-en.webp" alt="The Mist desktop: top bar, clock, weather, readiness and running cards, dock over a live wallpaper of the Earth from orbit" width="100%">

<table>
  <tr>
    <td align="center" width="33%"><h3>44 MB</h3><sub>memory of the whole shell at idle</sub></td>
    <td align="center" width="33%"><h3>0</h3><sub>OpenGL contexts in the shell process</sub></td>
    <td align="center" width="33%"><h3>8 / s</h3><sub>wake-ups at idle, no polling</sub></td>
  </tr>
</table>

**[Tour](#tour) · [What you get](#what-you-get) · [Why it is light](#why-it-is-light) · [mist-comp](#mist-comp) ·
[Install](#install) · [Keys](#keys-and-scripting) · [Develop](#develop)**

</div>

Mist is two programs, and each one works without the other:

| | What it is | Where it runs |
|---|---|---|
| **The shell** (`mist-ui`, `mist-wall`) | bar, dock, Dynamic Island, desktop widgets, launcher, control centre, notifications, lock screen, polkit agent, in one process; plus a file manager, a video player and ten small apps | Hyprland, mist-comp, or [a window](#2-try-it-in-a-window) on the desktop you already use |
| **The compositor** ([`mist-comp`](#mist-comp)) | a Wayland compositor on Smithay, with its own greeter | a login session of its own, next to Hyprland |

The look borrows from macOS on purpose; everything under it is a Linux desktop.

> [!NOTE]
> Mist is one person's daily desktop (Arch / CachyOS, two monitors, NVIDIA). It is shared because it works,
> not because it is finished: expect to read some code.

## Quick start

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
mist-try
```

The whole desktop in a window on the one you use now; close it and nothing stays behind. Arch package and dependencies: [Install](#install).

## New in 0.6.0

- **Ten new apps:** Photos, Documents, Markup, Notes, Clock, Calculator, System Monitor, Disk Usage, Recorder, Mirror.
- **Your own desktop and lock screen:** free placement, ten ready-made styles for each, a live preview with undo.
- **Settings rebuilt:** every page in the sidebar, and a search that opens the page at the right row.
- **A quieter bar and island:** icons show up when they matter, and nothing repeats the desktop's clock.

Everything else: [CHANGELOG.md](CHANGELOG.md).

## Tour

### The desktop

<div align="center">

<img src="docs/img/island.webp" alt="Dynamic Island: a notification, the volume, rain soon, the next event" width="100%">

<sub>Dynamic Island: media, timers, calls, notifications, volume, rain in the next hour, the next event</sub>

</div>

- **Top bar and dock:** active app, system tray, network and sound; Bluetooth, the phone and system load appear only
  when they matter. Pinned and running apps with magnification and live window thumbnails.
- **Clock and glass cards:** weather, Garmin readiness, running, music, calendar, system, world clocks, notes with
  to-dos, Sun and Moon, a photo frame, device batteries. Garmin cards show your own Garmin Connect data from a
  local SQLite file and stay hidden until you log in once ([guide](docs/guides/garmin.md)).
- **Your layout:** up to 8 cards, in a row or placed freely, with ten ready-made styles or your own colours, corners,
  shadows and clock typeface. Whole desktops can be saved as sets.
- **Island:** a click on the pill opens its card, a second click closes it. It counts down to the next event and
  shows how long a screen recording runs (click it to stop). A mistake in a configuration file is reported there, with
  the line and column.

### Weather and live wallpapers

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/img/weather.webp" alt="The weather card in the rain, over its live sky" width="100%"><br><sub>The weather card's sky follows the weather and the hour you point at</sub></td>
    <td width="50%" align="center"><img src="docs/img/wallpaper.webp" alt="A whale above the clouds, a live wallpaper" width="100%"><br><sub>Live wallpapers in GLSL, photos, or the sky of the current weather</sub></td>
  </tr>
</table>

<img src="docs/img/wallpapers.webp" alt="Nine live wallpapers: ocean at sunset, castle above the clouds, whale, fox and aurora, koi pond, sakura, black hole, synthwave, mushroom village" width="100%">

46 live scenes: landscapes, fairy tales and night scenes. Some follow the real sun, moon and weather. Only the
scene on screen is compiled, and it is drawn at low GPU priority so it does not hold up your windows.
[Weather](https://open-meteo.com) comes from Open-Meteo, no account.

### Panels

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/img/panels/start.webp" alt="Start: search field, favourite apps, today's calendar, the phone" width="100%"><br><sub><b>Start</b>: apps, files, commands, today and the phone</sub></td>
    <td width="50%" align="center"><img src="docs/img/panels/spotlight.webp" alt="Spotlight answering 128*42" width="100%"><br><sub><b>Spotlight</b>: apps, files, math, units, time zones, emoji, web</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/img/panels/control.webp" alt="Control centre" width="100%"><br><sub><b>Control centre</b>: network, Bluetooth, phone, sound, night light</sub></td>
    <td align="center"><img src="docs/img/panels/calendar.webp" alt="Calendar" width="100%"><br><sub><b>Calendar</b>: the month, the agenda, new events</sub></td>
  </tr>
</table>

Also: app switcher, notification centre, clipboard history, emoji picker, session menu, window snapping in the
style of Windows 11 (`Super + Z`), a lock screen on PAM with its own background and layout, and screenshots over a frozen
screen with OCR and a colour picker.

### Apps

<table>
  <tr>
    <td width="33%" align="center"><img src="docs/img/panels/files.webp" alt="Mist Files: a folder in the details view" width="100%"><br><sub><b>Mist Files</b>: tabs, previews, smart search, USB drives; also the file chooser of every app</sub></td>
    <td width="33%" align="center"><img src="docs/img/panels/player.webp" alt="Mist Player: the controls over a video" width="100%"><br><sub><b>Mist Player</b> on libmpv: chapters, tracks, MPRIS, picture in picture</sub></td>
    <td width="33%" align="center"><img src="docs/img/panels/settings.webp" alt="Settings, the Desktop &amp; widgets page with its live preview" width="100%"><br><sub><b>Settings</b>: every option in one window, applied at once, with a live preview of the desktop</sub></td>
  </tr>
</table>

<div align="center">

<img src="docs/img/apps.webp" alt="Six of the small apps: Photos, Markup, Documents, Notes, Clock and Calculator" width="100%">

<sub>Six of the ten small apps; the others are System Monitor, Disk Usage, Recorder and Mirror</sub>

</div>

### Themes

<img src="docs/img/themes.webp" alt="The Settings window in the seven built-in themes" width="100%">

Mist, Catppuccin, Nord, Gruvbox, Tokyo Night, Rosé Pine, Dracula, or your own JSON file. Glass, windows and
accent switch live, in the shell and in the apps.

<div align="center">

<a href="https://youtu.be/mwisDtz0Yd0"><img src="docs/img/demo-poster.webp" alt="Mist demo video (40 s)" width="720"></a>

<sub>40 s demo of an earlier version, recorded in a headless <code>mist-comp</code> session with demo data · <a href="https://github.com/user-attachments/assets/ed8137a5-daf5-488e-8515-686aa54e6e07">MP4</a></sub>

</div>

## What you get

Mist replaces the usual pile of separate programs:

| Instead of | Mist has |
|---|---|
| a notification daemon, polkit agent, locker, idle daemon | all four in the shell |
| a file manager, video player, settings app | Mist Files, Mist Player, Settings |
| an image viewer, PDF reader, screenshot editor | Mist Photos, Documents (needs poppler), Markup |
| a calculator, a system monitor | Mist Calculator, System Monitor |
| a text editor, clock and alarms, disk analyser | Mist Notes, Clock, Disk Usage |
| a voice recorder, a webcam app | Mist Recorder, Mirror |
| `pavucontrol` for ports and device profiles | the sound page of the control centre |
| a Bluetooth agent | pairing with a PIN or a code, asked in a sheet (keyboards, phones, older headsets) |
| a USB automounter | USB sticks, SD cards and disks in Files: click to mount, button to eject (encrypted volumes not yet) |
| a phone companion | KDE Connect: battery, notifications, texts, contacts, calls in the island (ADB fallback for calls) |
| updating by hand | Settings > Updates installs a new release, verifies it and rolls back if it fails (from 0.5.0) |

The interface is in **English, Polski, Deutsch, Español and Français**, following `$LANG` or the choice in
Settings. A language is one JSON file in [native/assets/i18n](native/assets/i18n).

## Why it is light

Mist started as a Quickshell config that used 428 MB and 9.5 % CPU at idle. It was rewritten one surface at a
time around three rules:

- **Draw on the CPU.** `mist-ui` paints `wl_shm` buffers with [tiny-skia] and [swash] and redraws only what
  changed. On NVIDIA every OpenGL context costs 100 to 160 MB before the first pixel; `mist-ui` has none.
- **Wait for events.** State comes from the compositor socket, D-Bus, `pactl subscribe` and inotify, and hidden
  surfaces do no work. The idle shell wakes 8 times a second.
- **One GPU process, only while it shows something.** `mist-wall` draws live wallpapers, the weather card's sky
  and the wallpaper gallery. With a photo wallpaper and none of those it exits, and `mist-ui` draws the photo.

<p align="center"><img src="docs/img/memory.svg" alt="Idle memory (PSS) of each shell alone, from swaybar at 6 MB to Noctalia at 192 MB: Mist with a photo wallpaper 44 MB, Mist with the live wallpaper 144 MB" width="100%"></p>

<details>
<summary><b>The numbers</b>: shells and compositors measured the same way</summary>

<br>

**Shells.** Each one alone in a fresh headless sway on the GPU (RTX 4060, two 1080p outputs), with the
configuration its package ships; 3 runs, median, November 2026, Mist 0.3 ([bench/shells.sh](bench/shells.sh)). *Idle*: nothing happens
for a minute. *Active*: a workspace switch every 2 s, a window opened every 6 s, a notification every 10 s.
CPU is % of one core.

| Shell | What it draws | Memory (PSS) | GPU memory | CPU idle | CPU active |
|---|---|---|---|---|---|
| swaybar (sway 1.12) | bar | 6 MB | – | 0 % | 0.03 % |
| Waybar 0.15 | bar | 34 MB | – | 0.03 % | 0.38 % |
| **Mist, photo wallpaper** | bar, dock, island, desktop widgets, notifications, wallpaper | **44 MB** | – | 0.14 % | 0.66 % |
| nwg-panel 0.12 | bar | 59 MB | – | 0.09 % | 0.23 % |
| **Mist, live wallpaper** | all of that, the wallpaper a live GLSL scene | 144 MB | 50 MiB | 0.79 % | 1.34 % |
| Ironbar 0.19 | bar | 158 MB | 9 MiB | 0.35 % | 0.42 % |
| Quickshell 0.3, one empty `PanelWindow` | an empty bar | 161 MB | 6 MiB | 0 % | 0 % |
| Noctalia 5.4 | bar, photo wallpaper (and its first-run dialog) | 192 MB | 60 MiB | 0.10 % | 4.01 % |

**Compositors.** Headless on the same GPU at 1920×1080 60 Hz, 5 runs
([bench/compositors.sh](bench/compositors.sh)). With nothing on screen all of them use 0 % CPU.

| Compositor | Memory (PSS) | CPU, a client drawing on the CPU every frame | CPU, a fullscreen OpenGL client | CPU per OpenGL frame |
|---|---|---|---|---|
| **mist-comp** | 128 MB | **2.2 %** | 1.5 % | 0.25 ms |
| weston 15 | 129 MB | 3.3 % | **0.8 %** | **0.13 ms** |
| labwc 0.20 | 137 MB | 8.1 % | 8.9 % | 1.5 ms |
| sway 1.12 | 129 MB | 33.6 % | 8.3 % | 1.4 ms |

Hyprland and niri have no headless mode a script can start, so they are not in the table. Method, every run,
wake-ups, per-process numbers and the earlier live-session measurements:
[docs/BENCHMARKS.md](docs/BENCHMARKS.md).

</details>

## mist-comp

Mist's own Wayland compositor, about 15 000 lines of Rust on [Smithay], with a greeter. It runs the same shell
and answers enough of Hyprland's IPC that `hyprctl` and Mist's scripts work unchanged. It is experimental, and
the author's daily session next to Hyprland.

- **Windows:** title bars or the app's own, rounded corners and shadows, glass blur under translucent windows
  and panels, Overview (`Super + O`), a magnifier, workspace swipe that follows the fingers, Win + D to
  show the desktop.
- **Does no work it can skip:** a monitor redraws only when something on it changed; glass re-blurs only when
  what is behind it moved; a mouse move touches only the monitor it is on; a window covered by others gets one frame a
  second instead of sixty.
- **Session:** DRM / KMS through logind, hotplug, VRR, explicit sync, XWayland, screen sharing through the
  portal, about 45 protocols. After a crash the windows come back on their workspaces; `mist-session restart`
  loads a new build without logging out.
- **Tested:** more than 80 nested tests on a headless backend, run by CI on the software renderer.

Not there yet: tiling, tearing control, verified direct scan-out on NVIDIA. Configuration:
[docs/CONFIG.md](docs/CONFIG.md#compconf-outputs-mist-comp-only); `mist-comp migrate` converts a Hyprland
config. How to run it, the code and the tests: [native/mist-comp/README.md](native/mist-comp/README.md).

## Install

### 1. Get it

Arch: [packaging/arch/PKGBUILD](packaging/arch/PKGBUILD) builds `mist-shell-git`.

```bash
git clone https://github.com/wiktor-jozwiak/mist && cd mist/packaging/arch && makepkg -si
```

Anywhere else, from a checkout. The first script builds `mistd` (the backends), the second puts `mist-ui-bin`,
`mist-wall-bin`, `mist-comp` and `mist-try` in `~/.local/bin`:

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
```

```bash
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
```

Prebuilt binaries are attached to every [release](https://github.com/wiktor-jozwiak/mist/releases).

Updating: Settings > Updates, or `scripts/update.sh install <version>` (from 0.5.0). A checkout with local
changes is never touched.

<details>
<summary>Dependencies</summary>

<br>

**Build:** `rust`, `pkgconf`, `libxkbcommon`, `pam`, `wayland`, `mesa`; for `mist-comp` also `libinput`,
`libseat`, `libdrm`, `systemd-libs`.

**Runtime:** `pipewire-pulse`, `wireplumber`, `networkmanager`, `wl-clipboard`, `grim`, `slurp`, `polkit`,
`noto-fonts`, `noto-fonts-emoji`. Optional: `ddcutil` (monitor brightness), `kdeconnect` or `android-tools`
(phone), `bluez` and `bluez-utils` (Bluetooth), `udisks2` (USB drives). What each one turns on: [docs/CONFIG.md](docs/CONFIG.md#optional-integrations).

**Font:** the UI is drawn for SF Pro, which Mist cannot ship. Without it Mist uses Inter, then Noto Sans.

</details>

### 2. Try it in a window

```bash
mist-try
```

The whole desktop (its compositor, bar, dock, island, widgets) in one window on Hyprland, Sway, GNOME or KDE.
It has its own runtime directory and D-Bus session bus, so your notifications, tray and polkit agent stay
where they are; close the window and it is gone. Options: `MIST_TRY_SIZE=1600x1000`, `MIST_TRY_KEYBOARD=de`,
`MIST_THEME=nord`.

### 3. Make it your desktop

- **On Hyprland:** load [examples/hyprland/mist.lua](examples/hyprland/mist.lua) from your config and remove
  other bars, notification daemons and polkit agents.
- **On mist-comp:** `native/mist-comp/session/install-session.sh --greeter` adds a Mist session to the login
  screen; Hyprland stays.

## Keys and scripting

| Key | Action | | Key | Action |
|---|---|---|---|---|
| `Super` | Start | | `Super + A` | notification centre |
| `Super + Space` | Spotlight | | `Super + V` | clipboard history |
| `Super + Tab` | app switcher | | `Super + .` | emoji |
| `Super + I` | control centre | | `Super + L` | lock |
| `Super + Shift + S` | screenshot | | right click on the desktop | settings |

Everything can be scripted: `mist-ui-bin msg mist toggle spotlight`, `mist-ui-bin msg ui stats`. Settings live
in `~/.config/mist/`, every file is described in [docs/CONFIG.md](docs/CONFIG.md); the log is
`~/.cache/mist/ui.log`.

## Develop

```bash
cd native && cargo build --release && cargo test --release
```

Every surface renders offscreen, so changes can be checked without touching the running session:
`mist-ui-bin --pane-png spotlight 1920 1080 out.png`, `mist-ui-bin --desk-png dir`,
`mist-wall-bin --png out.ppm dunes 1920 1080` (needs a Wayland display). `native/mist-comp/tests/run-all.sh` runs the compositor tests
in a nested window. More in [native/README.md](native/README.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

The pictures on this page come from the same offscreen renders, with demo data: `docs/img/hero.sh`,
`docs/img/panels.sh`, `docs/img/gifs.sh`, `docs/img/wallpapers.sh`.

| Path | What |
|---|---|
| `native/mist-ui` | every shell surface |
| `native/mist-wall` | the GPU wallpaper process |
| `native/mist-comp` | the compositor, session and greeter |
| `scripts/mistd` | backends: system stats, phone, calls, clipboard, Garmin sync |
| `shaders/` | wallpaper and sky shaders |
| `bench/` | the benchmark harness and its results |
| tag `legacy-qml` | the original Quickshell version |

## Community

Questions, bug reports, ideas or screenshots of your setup: join the [Mist Discord support server](https://discord.gg/KcJAmm2mjm).

## Star history

<a href="https://star-history.com/#wiktor-jozwiak/mist&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date&theme=dark">
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date">
    <img alt="Star history of wiktor-jozwiak/mist" src="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date" width="100%">
  </picture>
</a>

## Credits

Built on [Smithay], [smithay-client-toolkit], [tiny-skia], [swash], [resvg], [zbus] and [Tabler Icons].
The first version ran on [Quickshell], with [Noctalia] as a reference.
AI coding assistants help with the development.

<sub>Mist is not affiliated with Apple. macOS, Dynamic Island, Spotlight and SF Pro are trademarks of Apple Inc.,
named here only to describe the design inspiration.</sub>

[GPL-3.0](LICENSE)

[tiny-skia]: https://github.com/linebender/tiny-skia
[swash]: https://github.com/dfrg/swash
[resvg]: https://github.com/linebender/resvg
[zbus]: https://github.com/dbus2/zbus
[Smithay]: https://github.com/Smithay/smithay
[smithay-client-toolkit]: https://github.com/Smithay/client-toolkit
[Tabler Icons]: https://tabler.io/icons
[Quickshell]: https://quickshell.org
[Noctalia]: https://github.com/noctalia-dev/noctalia
