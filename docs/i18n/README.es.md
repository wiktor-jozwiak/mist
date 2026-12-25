<div align="center">

<img src="../img/logo.svg" alt="" width="104">

# Mist

**Un entorno de escritorio y un compositor Wayland para Linux, escritos en Rust y dibujados en la CPU.**

[![CI](https://img.shields.io/github/actions/workflow/status/wiktor-jozwiak/mist/ci.yml?branch=main&style=flat-square&label=CI)](../../.github/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/wiktor-jozwiak/mist?style=flat-square&color=3b82f6)](https://github.com/wiktor-jozwiak/mist/releases)
[![Stars](https://img.shields.io/github/stars/wiktor-jozwiak/mist?style=flat-square&color=e2a03f)](https://github.com/wiktor-jozwiak/mist/stargazers)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-8d8590?style=flat-square)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-chat-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/4rRabwQTPE)
[![Discord](https://img.shields.io/badge/discord-support-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/KcJAmm2mjm)

[English](../../README.md) · [Polski](README.pl.md) · [Deutsch](README.de.md) ·
[Español](README.es.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

<br>

<img src="../img/desktop-en.webp" alt="El escritorio Mist: barra superior, reloj, tarjetas de tiempo, disposición y carrera, dock" width="100%">

<table>
  <tr>
    <td align="center" width="33%"><h3>44 MB</h3><sub>de memoria para todo el shell en reposo</sub></td>
    <td align="center" width="33%"><h3>0</h3><sub>contextos OpenGL en el proceso del shell</sub></td>
    <td align="center" width="33%"><h3>8 / s</h3><sub>despertares en reposo, sin sondeo</sub></td>
  </tr>
</table>

**[Recorrido](#recorrido) · [Qué ofrece](#qué-ofrece) · [Por qué es ligero](#por-qué-es-ligero) · [mist-comp](#mist-comp) ·
[Instalación](#instalación) · [Teclas](#teclas-y-scripts) · [Desarrollo](#desarrollo)**

</div>

Mist son dos programas, y cada uno funciona sin el otro:

| | Qué es | Dónde funciona |
|---|---|---|
| **El entorno** (`mist-ui`, `mist-wall`) | barra, dock, Dynamic Island, widgets del escritorio, buscador, centro de control, notificaciones, pantalla de bloqueo, agente polkit, en un solo proceso; además, un gestor de archivos, un reproductor de vídeo y diez aplicaciones pequeñas | Hyprland, mist-comp o [una ventana](#2-pruébalo-en-una-ventana) en el escritorio que ya usas |
| **El compositor** ([`mist-comp`](#mist-comp)) | un compositor Wayland sobre Smithay, con su propia pantalla de inicio de sesión | una sesión propia, junto a Hyprland |

El aspecto se inspira en macOS a propósito; por debajo es un escritorio Linux.

> [!NOTE]
> Mist es el escritorio diario de una persona (Arch / CachyOS, dos monitores, NVIDIA). Se comparte porque
> funciona, no porque esté terminado: cuenta con leer algo de código.

## Inicio rápido

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
mist-try
```

Todo el escritorio en una ventana sobre el que ya usas; ciérrala y no queda nada. Paquete de Arch y dependencias: [Instalación](#instalación).

## Novedades de 0.6.0

- **Diez aplicaciones nuevas:** Fotos, Documentos, Anotar, Notas, Reloj, Calculadora, Monitor del sistema, Uso del disco, Grabadora, Espejo.
- **Escritorio y pantalla de bloqueo a tu gusto:** colocación libre, diez estilos listos para cada uno, vista previa en vivo con deshacer.
- **Ajustes rehechos:** cada página en la barra lateral, y la búsqueda abre la página en la fila correcta.
- **Barra e isla más tranquilas:** los iconos aparecen cuando importan y nada repite el reloj del escritorio.

Todo lo demás: [CHANGELOG.md](../../CHANGELOG.md) (en inglés).

## Recorrido

### El escritorio

<div align="center">

<img src="../img/island.webp" alt="Dynamic Island: una notificación, el volumen, lluvia inminente, el próximo evento" width="100%">

<sub>Dynamic Island: multimedia, temporizadores, llamadas, notificaciones, volumen, lluvia en la próxima hora, el próximo evento</sub>

</div>

- **Barra y dock:** aplicación activa, bandeja del sistema, red y sonido; Bluetooth, el teléfono y la carga del sistema
  solo cuando importan. Aplicaciones fijadas y abiertas, con ampliación y miniaturas en vivo de las ventanas.
- **Reloj y tarjetas de cristal:** tiempo, preparación de Garmin, carrera, música, calendario, sistema, relojes
  del mundo, notas con tareas, Sol y Luna, marco de fotos, baterías de dispositivos. Las tarjetas de Garmin muestran
  tus datos de Garmin Connect desde un archivo SQLite local y siguen ocultas hasta que inicies sesión una vez
  ([guía](../guides/garmin.md)).
- **Tu disposición:** hasta 8 tarjetas, en fila o colocadas libremente, con diez estilos listos o tus propios colores,
  esquinas, sombras y tipo de letra del reloj. Un escritorio entero se puede guardar como conjunto.
- **Isla:** un clic en la píldora abre su tarjeta y otro la cierra. Cuenta atrás hasta el próximo evento y muestra
  cuánto dura una grabación de pantalla (un clic la detiene). Un error en un archivo de configuración se avisa ahí, con
  la línea y la columna.

### Tiempo y fondos animados

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/weather.webp" alt="La tarjeta del tiempo bajo la lluvia, sobre su cielo en vivo" width="100%"><br><sub>El cielo de la tarjeta sigue el tiempo y la hora que señalas</sub></td>
    <td width="50%" align="center"><img src="../img/wallpaper.webp" alt="Una ballena sobre las nubes, un fondo animado" width="100%"><br><sub>Fondos animados en GLSL, fotos o el cielo del tiempo actual</sub></td>
  </tr>
</table>

<img src="../img/wallpapers.webp" alt="Nueve fondos animados: océano al atardecer, castillo sobre las nubes, ballena, zorro y aurora, estanque de koi, sakura, agujero negro, synthwave, aldea de setas" width="100%">

46 escenas animadas: paisajes, cuentos y escenas nocturnas. Algunas siguen al sol, la luna y el tiempo reales.
Solo se compila la escena visible y se dibuja con prioridad baja de GPU, para no retrasar las ventanas.
El [tiempo](https://open-meteo.com) viene de Open-Meteo, sin cuenta.

### Paneles

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/panels/start.webp" alt="Inicio: campo de búsqueda, aplicaciones favoritas, el calendario de hoy, el teléfono" width="100%"><br><sub><b>Inicio</b>: aplicaciones, archivos, órdenes, el día de hoy y el teléfono</sub></td>
    <td width="50%" align="center"><img src="../img/panels/spotlight.webp" alt="Spotlight respondiendo 128*42" width="100%"><br><sub><b>Spotlight</b>: aplicaciones, archivos, cálculos, unidades, zonas horarias, emoji, web</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../img/panels/control.webp" alt="Centro de control" width="100%"><br><sub><b>Centro de control</b>: red, Bluetooth, teléfono, sonido, luz nocturna</sub></td>
    <td align="center"><img src="../img/panels/calendar.webp" alt="Calendario" width="100%"><br><sub><b>Calendario</b>: el mes, la agenda, eventos nuevos</sub></td>
  </tr>
</table>

Además: selector de aplicaciones, centro de notificaciones, historial del portapapeles, selector de emoji, menú de
sesión, ajuste de ventanas al estilo de Windows 11 (`Super + Z`), pantalla de bloqueo con PAM, con fondo y disposición propios, y capturas sobre la
pantalla congelada, con OCR y cuentagotas.

### Aplicaciones

<table>
  <tr>
    <td width="33%" align="center"><img src="../img/panels/files.webp" alt="Mist Files: una carpeta en la vista de detalles" width="100%"><br><sub><b>Mist Files</b>: pestañas, vistas previas, búsqueda inteligente, unidades USB; también el selector de archivos de todas las aplicaciones</sub></td>
    <td width="33%" align="center"><img src="../img/panels/player.webp" alt="Mist Player: los controles sobre un vídeo" width="100%"><br><sub><b>Mist Player</b> sobre libmpv: capítulos, pistas, MPRIS, imagen en imagen</sub></td>
    <td width="33%" align="center"><img src="../img/panels/settings.webp" alt="Ajustes, la página Escritorio y widgets con su vista previa en vivo" width="100%"><br><sub><b>Ajustes</b>: todas las opciones en una ventana, aplicadas al momento, con vista previa del escritorio en vivo</sub></td>
  </tr>
</table>

<div align="center">

<img src="../img/apps.webp" alt="Seis de las aplicaciones pequeñas: Fotos, Anotar, Documentos, Notas, Reloj y Calculadora" width="100%">

<sub>Seis de las diez aplicaciones pequeñas; las demás son Monitor del sistema, Uso del disco, Grabadora y Espejo</sub>

</div>

### Temas

<img src="../img/themes.webp" alt="La ventana de Ajustes en los siete temas incluidos" width="100%">

Mist, Catppuccin, Nord, Gruvbox, Tokyo Night, Rosé Pine, Dracula o tu propio archivo JSON. El cristal, las ventanas y el acento cambian en vivo, en el shell y en las aplicaciones.

<div align="center">

<a href="https://youtu.be/mwisDtz0Yd0"><img src="../img/demo-poster.webp" alt="Mist demo video (40 s)" width="720"></a>

<sub>Demo de 40 s de una versión anterior, grabada en una sesión <code>mist-comp</code> sin monitor, con datos de ejemplo · <a href="https://github.com/user-attachments/assets/ed8137a5-daf5-488e-8515-686aa54e6e07">MP4</a></sub>

</div>

## Qué ofrece

Mist sustituye el montón habitual de programas sueltos:

| En lugar de | Mist tiene |
|---|---|
| demonio de notificaciones, agente polkit, bloqueo de pantalla, demonio de inactividad | los cuatro en el shell |
| gestor de archivos, reproductor de vídeo, aplicación de ajustes | Mist Files, Mist Player, Ajustes |
| un visor de imágenes, un lector de PDF, un editor de capturas | Fotos, Documentos (necesita poppler), Anotar |
| una calculadora, un monitor del sistema | Calculadora, Monitor del sistema |
| un editor de texto, un reloj con alarmas, un analizador de disco | Notas, Reloj, Uso del disco |
| una grabadora de voz, una aplicación de cámara | Grabadora, Espejo |
| `pavucontrol` para puertos y perfiles de dispositivos | la página de sonido del centro de control |
| un agente de Bluetooth | emparejamiento con PIN o código en un diálogo (teclados, teléfonos, auriculares antiguos) |
| un montador automático de USB | memorias USB, tarjetas SD y discos en Files: clic para montar, botón para expulsar (cifrados aún no) |
| una aplicación para el teléfono | KDE Connect: batería, notificaciones, SMS, contactos, llamadas en la isla (ADB como alternativa) |
| actualizar a mano | Ajustes > Actualizaciones instala una versión nueva, la verifica y la revierte si falla (desde 0.5.0) |

La interfaz está en **español, inglés, polaco, alemán y francés**, según `$LANG` o lo elegido en Ajustes. Un
idioma es un archivo JSON en [native/assets/i18n](../../native/assets/i18n).

## Por qué es ligero

Mist empezó como una configuración de Quickshell que usaba 428 MB y un 9,5 % de CPU en reposo. Se reescribió
superficie a superficie siguiendo tres reglas:

- **Dibujar en la CPU.** `mist-ui` pinta búferes `wl_shm` con [tiny-skia] y [swash] y solo redibuja lo que
  cambió. En NVIDIA cada contexto OpenGL cuesta entre 100 y 160 MB antes del primer píxel; `mist-ui` no tiene
  ninguno.
- **Esperar eventos.** El estado llega del socket del compositor, D-Bus, `pactl subscribe` e inotify, y las
  superficies ocultas no trabajan. En reposo el entorno se despierta 8 veces por segundo.
- **Un solo proceso de GPU, y solo mientras muestra algo.** `mist-wall` dibuja los fondos animados, el cielo
  de la tarjeta del tiempo y la galería de fondos. Con una foto de fondo y sin nada de eso se cierra, y la
  foto la dibuja `mist-ui`.

<p align="center"><img src="../img/memory.svg" alt="Memoria en reposo (PSS) de cada shell sola, de swaybar con 6 MB a Noctalia con 192 MB: Mist con una foto de fondo 44 MB, Mist con fondo animado 144 MB" width="100%"></p>

<details>
<summary><b>Los números</b>: shells y compositores medidos igual</summary>

<br>

**Shells.** Cada una sola en un sway sin pantalla recién iniciado sobre la GPU (RTX 4060, dos salidas 1080p),
con la configuración de su paquete; 3 ejecuciones, mediana, noviembre de 2026, Mist 0.3 ([bench/shells.sh](../../bench/shells.sh)).
*En reposo*: no pasa nada durante un minuto. *Activa*: un cambio de escritorio cada 2 s, una ventana nueva
cada 6 s, una notificación cada 10 s. CPU en % de un núcleo.

| Shell | Qué dibuja | Memoria (PSS) | Memoria de GPU | CPU en reposo | CPU activa |
|---|---|---|---|---|---|
| swaybar (sway 1.12) | barra | 6 MB | – | 0 % | 0,03 % |
| Waybar 0.15 | barra | 34 MB | – | 0,03 % | 0,38 % |
| **Mist, foto de fondo** | barra, dock, isla, widgets del escritorio, notificaciones, fondo | **44 MB** | – | 0,14 % | 0,66 % |
| nwg-panel 0.12 | barra | 59 MB | – | 0,09 % | 0,23 % |
| **Mist, fondo animado** | todo eso, con una escena GLSL animada como fondo | 144 MB | 50 MiB | 0,79 % | 1,34 % |
| Ironbar 0.19 | barra | 158 MB | 9 MiB | 0,35 % | 0,42 % |
| Quickshell 0.3, un `PanelWindow` vacío | una barra vacía | 161 MB | 6 MiB | 0 % | 0 % |
| Noctalia 5.4 | barra, foto de fondo (y su diálogo de primer inicio) | 192 MB | 60 MiB | 0,10 % | 4,01 % |

**Compositores.** Sin pantalla en la misma GPU, 1920×1080 60 Hz, 5 ejecuciones
([bench/compositors.sh](../../bench/compositors.sh)). Sin nada en pantalla todos usan un 0 % de CPU.

| Compositor | Memoria (PSS) | CPU, un cliente que dibuja en la CPU cada fotograma | CPU, un cliente OpenGL a pantalla completa | CPU por fotograma OpenGL |
|---|---|---|---|---|
| **mist-comp** | 128 MB | **2,2 %** | 1,5 % | 0,25 ms |
| weston 15 | 129 MB | 3,3 % | **0,8 %** | **0,13 ms** |
| labwc 0.20 | 137 MB | 8,1 % | 8,9 % | 1,5 ms |
| sway 1.12 | 129 MB | 33,6 % | 8,3 % | 1,4 ms |

Hyprland y niri no tienen un modo sin pantalla que un script pueda iniciar, por eso no están en la tabla.
Método, cada ejecución, despertares, cifras por proceso y las mediciones anteriores en la sesión real:
[docs/BENCHMARKS.md](../BENCHMARKS.md).

</details>

## mist-comp

El compositor Wayland propio de Mist, unas 15 000 líneas de Rust sobre [Smithay], con pantalla de inicio de
sesión. Ejecuta el mismo entorno y responde a suficiente IPC de Hyprland como para que `hyprctl` y los scripts
de Mist funcionen sin cambios. Es experimental y es la sesión diaria del autor junto a Hyprland.

- **Ventanas:** barras de título de Mist o las de la aplicación, esquinas redondeadas y sombras, desenfoque de
  cristal bajo ventanas y paneles translúcidos, Overview (`Super + O`), una lupa, cambio de escritorio que
  sigue a los dedos, Win + D muestra el escritorio.
- **No hace el trabajo que puede evitar:** un monitor solo se redibuja si algo cambió en él; el cristal solo
  se vuelve a desenfocar si algo detrás se movió; un movimiento del ratón solo afecta al monitor en el que está; una ventana tapada recibe un fotograma por segundo en lugar
  de sesenta.
- **Sesión:** DRM / KMS mediante logind, conexión de monitores en caliente, VRR, explicit sync, XWayland,
  compartir pantalla mediante el portal, unos 45 protocolos. Tras un fallo las ventanas vuelven a sus
  escritorios; `mist-session restart` carga una versión nueva sin cerrar sesión.
- **Probado:** más de 80 pruebas anidadas sobre un backend sin monitor, ejecutadas en la CI con el renderizador por
  software.

Aún no: mosaico, control del tearing, scan-out directo verificado en NVIDIA. Configuración:
[docs/CONFIG.md](../CONFIG.md#compconf-outputs-mist-comp-only); `mist-comp migrate` convierte una configuración de Hyprland.

## Instalación

### 1. Consíguelo

Arch: [packaging/arch/PKGBUILD](../../packaging/arch/PKGBUILD) construye `mist-shell-git`.

```bash
git clone https://github.com/wiktor-jozwiak/mist && cd mist/packaging/arch && makepkg -si
```

En cualquier otro sistema, desde un clon. El primer script compila `mistd` (los backends), el segundo coloca
`mist-ui-bin`, `mist-wall-bin`, `mist-comp` y `mist-try` en `~/.local/bin`:

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
```

```bash
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
```

Cada [versión](https://github.com/wiktor-jozwiak/mist/releases) incluye binarios ya compilados.

Actualizar: Ajustes > Actualizaciones o `scripts/update.sh install <versión>` (desde 0.5.0). Un checkout con cambios locales no se toca nunca.

<details>
<summary>Dependencias</summary>

<br>

**Compilación:** `rust`, `pkgconf`, `libxkbcommon`, `pam`, `wayland`, `mesa`; para `mist-comp` también
`libinput`, `libseat`, `libdrm`, `systemd-libs`.

**Ejecución:** `pipewire-pulse`, `wireplumber`, `networkmanager`, `wl-clipboard`, `grim`, `slurp`, `polkit`,
`noto-fonts`, `noto-fonts-emoji`. Opcional: `ddcutil` (brillo del monitor), `kdeconnect` o `android-tools` (teléfono), `bluez` y `bluez-utils` (Bluetooth), `udisks2` (unidades USB). Qué activa cada una: [docs/CONFIG.md](../CONFIG.md#optional-integrations).

**Fuente:** la interfaz está pensada para SF Pro, que Mist no puede incluir. Sin ella usa Inter y después
Noto Sans.

</details>

### 2. Pruébalo en una ventana

```bash
mist-try
```

El escritorio entero (su compositor, barra, dock, isla, widgets) en una ventana sobre Hyprland, Sway, GNOME o
KDE. Tiene su propio directorio de ejecución y su propio bus de sesión D-Bus, así que tus notificaciones, tu
bandeja y tu agente polkit se quedan donde están; cierra la ventana y desaparece. Opciones:
`MIST_TRY_SIZE=1600x1000`, `MIST_TRY_KEYBOARD=de`, `MIST_THEME=nord`.

### 3. Conviértelo en tu escritorio

- **En Hyprland:** carga [examples/hyprland/mist.lua](../../examples/hyprland/mist.lua) desde tu configuración y
  quita otras barras, demonios de notificaciones y agentes polkit.
- **En mist-comp:** `native/mist-comp/session/install-session.sh --greeter` añade una sesión Mist a la pantalla
  de inicio; Hyprland se queda.

## Teclas y scripts

| Tecla | Acción | | Tecla | Acción |
|---|---|---|---|---|
| `Super` | Inicio | | `Super + A` | centro de notificaciones |
| `Super + Space` | Spotlight | | `Super + V` | historial del portapapeles |
| `Super + Tab` | cambiador de aplicaciones | | `Super + .` | emoji |
| `Super + I` | centro de control | | `Super + L` | bloquear |
| `Super + Shift + S` | captura | | clic derecho en el escritorio | ajustes |

Todo se puede automatizar: `mist-ui-bin msg mist toggle spotlight`, `mist-ui-bin msg ui stats`. Los ajustes
están en `~/.config/mist/`, cada archivo se describe en [docs/CONFIG.md](../CONFIG.md); el registro es
`~/.cache/mist/ui.log`.

## Desarrollo

```bash
cd native && cargo build --release && cargo test --release
```

Cada superficie se renderiza fuera de pantalla, así que los cambios se comprueban sin tocar la sesión en marcha:
`mist-ui-bin --pane-png spotlight 1920 1080 out.png`, `mist-ui-bin --desk-png dir`,
`mist-wall-bin --png out.ppm dunes 1920 1080` (necesita una pantalla Wayland). `native/mist-comp/tests/run-all.sh` ejecuta las pruebas del
compositor en una ventana anidada. Más en [native/README.md](../../native/README.md) y
[CONTRIBUTING.md](../../CONTRIBUTING.md).

Las imágenes de esta página salen de los mismos renders fuera de pantalla, con datos de demostración:
`docs/img/hero.sh`, `docs/img/panels.sh`, `docs/img/gifs.sh`, `docs/img/wallpapers.sh`.

| Ruta | Qué |
|---|---|
| `native/mist-ui` | todas las superficies del entorno |
| `native/mist-wall` | el proceso de fondos en GPU |
| `native/mist-comp` | compositor, sesión y pantalla de inicio |
| `scripts/mistd` | backends: estadísticas del sistema, teléfono, llamadas, portapapeles, sincronización de Garmin |
| `shaders/` | shaders de fondos y cielo |
| `bench/` | las herramientas de medición y sus resultados |
| etiqueta `legacy-qml` | la versión original en Quickshell |

## Comunidad

Preguntas, errores, ideas o capturas de tu escritorio: entra en el [servidor de soporte de Mist en Discord](https://discord.gg/KcJAmm2mjm).

## Historial de estrellas

<a href="https://star-history.com/#wiktor-jozwiak/mist&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date&theme=dark">
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date">
    <img alt="Historial de estrellas de wiktor-jozwiak/mist" src="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date" width="100%">
  </picture>
</a>

## Créditos

Construido sobre [Smithay], [smithay-client-toolkit], [tiny-skia], [swash], [resvg], [zbus] y [Tabler Icons].
La primera versión funcionaba sobre [Quickshell], con [Noctalia] como referencia.
Los asistentes de programación con IA ayudan en el desarrollo.

<sub>Mist no está afiliado a Apple. macOS, Dynamic Island, Spotlight y SF Pro son marcas de Apple Inc., citadas
aquí solo para describir la inspiración del diseño.</sub>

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
