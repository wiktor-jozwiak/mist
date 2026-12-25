<div align="center">

<img src="../img/logo.svg" alt="" width="104">

# Mist

**面向 Linux 的 Wayland 桌面外壳和合成器，用 Rust 编写，在 CPU 上绘制。**

[![CI](https://img.shields.io/github/actions/workflow/status/wiktor-jozwiak/mist/ci.yml?branch=main&style=flat-square&label=CI)](../../.github/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/wiktor-jozwiak/mist?style=flat-square&color=3b82f6)](https://github.com/wiktor-jozwiak/mist/releases)
[![Stars](https://img.shields.io/github/stars/wiktor-jozwiak/mist?style=flat-square&color=e2a03f)](https://github.com/wiktor-jozwiak/mist/stargazers)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-8d8590?style=flat-square)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-chat-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/4rRabwQTPE)
[![Discord](https://img.shields.io/badge/discord-support-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/KcJAmm2mjm)

[English](../../README.md) · [Polski](README.pl.md) · [Deutsch](README.de.md) ·
[Español](README.es.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

<br>

<img src="../img/desktop-en.webp" alt="Mist 桌面：顶栏、时钟、天气、身体准备度和跑步卡片、Dock" width="100%">

<table>
  <tr>
    <td align="center" width="33%"><h3>44 MB</h3><sub>整个外壳空闲时的内存</sub></td>
    <td align="center" width="33%"><h3>0</h3><sub>外壳进程中的 OpenGL 上下文</sub></td>
    <td align="center" width="33%"><h3>8 / s</h3><sub>空闲时的唤醒次数，不轮询</sub></td>
  </tr>
</table>

**[一览](#一览) · [功能](#功能) · [为什么轻量](#为什么轻量) · [mist-comp](#mist-comp) ·
[安装](#安装) · [按键](#按键与脚本) · [开发](#开发)**

</div>

Mist 由两个程序组成，各自都能单独使用：

| | 是什么 | 运行在哪里 |
|---|---|---|
| **外壳**（`mist-ui`、`mist-wall`） | 顶栏、Dock、灵动岛、桌面小组件、搜索、控制中心、通知、锁屏、polkit 代理，都在一个进程里；另有文件管理器、视频播放器和十个小应用 | Hyprland、mist-comp，或者你现在桌面上的[一个窗口](#2-在窗口里试用) |
| **合成器**（[`mist-comp`](#mist-comp)） | 基于 Smithay 的 Wayland 合成器，带自己的登录界面 | 独立的登录会话，与 Hyprland 并存 |

外观有意借鉴 macOS；底下是一个 Linux 桌面。

> [!NOTE]
> Mist 是一个人的日常桌面（Arch / CachyOS、双显示器、NVIDIA）。公开它是因为它能用，而不是因为它已经完成：
> 你可能需要读一些代码。

## 快速开始

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
mist-try
```

在现有桌面的一个窗口里运行整个桌面，关掉窗口即不留痕迹。Arch 软件包与依赖见[安装](#安装)。

## 0.6.0 新内容

- **十个新应用**：照片、文档、标注、备忘录、时钟、计算器、系统监视器、磁盘用量、录音机、镜子。
- **自定义桌面和锁屏**：自由摆放，各有十种现成样式，实时预览并可撤销。
- **设置重做**：所有页面都在侧边栏，搜索会直接打开页面并定位到对应的行。
- **更安静的顶栏和灵动岛**：图标只在需要时出现，不再重复桌面上的时钟。

其他改动：[CHANGELOG.md](../../CHANGELOG.md)（英文）。

## 一览

### 桌面

<div align="center">

<img src="../img/island.webp" alt="灵动岛：一条通知、音量、即将下雨、下一个日程" width="100%">

<sub>灵动岛：媒体、计时器、来电、通知、音量、一小时内降雨、下一个日程</sub>

</div>

- **顶栏与 Dock：** 当前应用、系统托盘、网络和声音；蓝牙、手机和系统负载只在需要时出现。固定和运行中的应用，带放大
  效果和窗口实时缩略图。
- **时钟与玻璃卡片：** 天气、Garmin 身体状态、跑步、音乐、日历、系统、世界时钟、带待办的便笺、太阳和月亮、相框、
  设备电量。Garmin 卡片显示本地 SQLite 文件中你自己的 Garmin Connect 数据，登录一次之前保持隐藏（[指南](../guides/garmin.md)）。
- **自己的布局：** 最多 8 张卡片，排成一行或自由摆放；十种现成样式，也可以自定颜色、圆角、阴影和时钟字体。整个桌面
  可以保存为一套。
- **灵动岛：** 点击胶囊打开它的卡片，再点一次关闭。它会倒计时到下一个日程，并显示录屏已进行多久（点击即停止）。
  配置文件里的错误会在这里提示，并给出行号和列号。

### 天气与动态壁纸

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/weather.webp" alt="雨中的天气卡片，背后是实时天空" width="100%"><br><sub>天气卡片的天空随天气和你指向的时刻变化</sub></td>
    <td width="50%" align="center"><img src="../img/wallpaper.webp" alt="云海上的鲸鱼，一张动态壁纸" width="100%"><br><sub>GLSL 动态壁纸、照片，或当前天气的天空</sub></td>
  </tr>
</table>

<img src="../img/wallpapers.webp" alt="九张动态壁纸：海上日落、云上城堡、鲸鱼、狐狸与极光、锦鲤池、樱花、黑洞、合成波、蘑菇村" width="100%">

46 个动态场景：风景、童话和夜景，其中一些跟随真实的太阳、月亮和天气。只编译屏幕上正在显示的场景，
并以低 GPU 优先级绘制，不会拖慢窗口。[天气](https://open-meteo.com)来自 Open-Meteo，无需账号。

### 面板

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/panels/start.webp" alt="开始菜单：搜索框、常用应用、今天的日历、手机" width="100%"><br><sub><b>开始</b>：应用、文件、命令、今天和手机</sub></td>
    <td width="50%" align="center"><img src="../img/panels/spotlight.webp" alt="Spotlight 回答 128*42" width="100%"><br><sub><b>Spotlight</b>：应用、文件、计算、单位、时区、表情、网页</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../img/panels/control.webp" alt="控制中心" width="100%"><br><sub><b>控制中心</b>：网络、蓝牙、手机、声音、夜间模式</sub></td>
    <td align="center"><img src="../img/panels/calendar.webp" alt="日历" width="100%"><br><sub><b>日历</b>：月视图、日程、新建事件</sub></td>
  </tr>
</table>

此外还有：应用切换器、通知中心、剪贴板历史、表情选择器、会话菜单、Windows 11 风格的窗口贴靠（`Super + Z`）、
基于 PAM、可自定背景和布局的锁屏，以及冻结画面后截图（带 OCR 和取色器）。

### 应用

<table>
  <tr>
    <td width="33%" align="center"><img src="../img/panels/files.webp" alt="Mist Files：详细信息视图中的文件夹" width="100%"><br><sub><b>Mist Files</b>：标签页、预览、智能搜索、U 盘；同时也是所有应用的文件选择器</sub></td>
    <td width="33%" align="center"><img src="../img/panels/player.webp" alt="Mist Player：视频上的控制栏" width="100%"><br><sub>基于 libmpv 的 <b>Mist Player</b>：章节、音轨字幕、MPRIS、画中画</sub></td>
    <td width="33%" align="center"><img src="../img/panels/settings.webp" alt="设置的桌面与小组件页面，带实时预览" width="100%"><br><sub><b>设置</b>：所有选项集中在一个窗口，立即生效，并带桌面实时预览</sub></td>
  </tr>
</table>

<div align="center">

<img src="../img/apps.webp" alt="六个小应用：照片、标注、文档、备忘录、时钟和计算器" width="100%">

<sub>十个小应用中的六个；其余是系统监视器、磁盘用量、录音机和镜子</sub>

</div>

### 主题

<img src="../img/themes.webp" alt="七个内置主题下的设置窗口" width="100%">

Mist、Catppuccin、Nord、Gruvbox、Tokyo Night、Rosé Pine、Dracula，或你自己的 JSON 文件。玻璃、窗口和强调色在 shell 和应用中实时切换。

<div align="center">

<a href="https://youtu.be/mwisDtz0Yd0"><img src="../img/demo-poster.webp" alt="Mist demo video (40 s)" width="720"></a>

<sub>旧版本的 40 秒演示，在无显示器的 <code>mist-comp</code> 会话中用示例数据录制 · <a href="https://github.com/user-attachments/assets/ed8137a5-daf5-488e-8515-686aa54e6e07">MP4</a></sub>

</div>

## 功能

Mist 取代了通常那一堆独立程序：

| 代替 | Mist 提供 |
|---|---|
| 通知守护进程、polkit 代理、锁屏程序、空闲守护进程 | 这四项都在 shell 里 |
| 文件管理器、视频播放器、设置应用 | Mist Files、Mist Player、设置 |
| 图片查看器、PDF 阅读器、截图编辑器 | 照片、文档（需要 poppler）、标注 |
| 计算器、系统监视器 | 计算器、系统监视器 |
| 文本编辑器、带闹钟的时钟、磁盘分析工具 | 备忘录、时钟、磁盘用量 |
| 录音工具、摄像头应用 | 录音机、镜子 |
| 用于端口和设备配置的 `pavucontrol` | 控制中心的声音页面 |
| 蓝牙配对代理 | 在弹窗中用 PIN 或验证码配对（键盘、手机、老式耳机） |
| U 盘自动挂载工具 | Files 中的 U 盘、SD 卡和硬盘：点击挂载，按钮弹出（暂不支持加密卷） |
| 手机助手 | KDE Connect：电量、通知、短信、联系人、灵动岛来电（ADB 作为备用） |
| 手动更新 | 设置 > 更新会安装新版本、校验，失败时回退（0.5.0 起） |

界面支持**英语、波兰语、德语、西班牙语和法语**，跟随 `$LANG` 或设置中的选择。每种语言是
[native/assets/i18n](../../native/assets/i18n) 中的一个 JSON 文件。

## 为什么轻量

Mist 最初是一个 Quickshell 配置，空闲时占用 428 MB 内存和 9.5 % CPU。之后按照三条原则逐个界面重写：

- **在 CPU 上绘制。** `mist-ui` 用 [tiny-skia] 和 [swash] 绘制 `wl_shm` 缓冲区，只重绘发生变化的部分。在
  NVIDIA 上，每个 OpenGL 上下文在画出第一个像素之前就要占用 100 到 160 MB；`mist-ui` 一个也没有。
- **等待事件。** 状态来自合成器套接字、D-Bus、`pactl subscribe` 和 inotify，隐藏的界面不做任何工作。空闲时
  外壳每秒唤醒 8 次。
- **只有一个 GPU 进程，而且只在有内容要显示时运行。** `mist-wall` 绘制动态壁纸、天气卡片的天空和壁纸库。
  使用照片壁纸且没有这些内容时它会退出，由 `mist-ui` 绘制照片。

<p align="center"><img src="../img/memory.svg" alt="各 shell 单独运行时的空闲内存 (PSS)，从 swaybar 的 6 MB 到 Noctalia 的 192 MB：使用照片壁纸的 Mist 44 MB，使用动态壁纸的 Mist 144 MB" width="100%"></p>

<details>
<summary><b>数据</b>：以相同方法测量的外壳与合成器</summary>

<br>

**Shell。** 每个 shell 单独运行在全新的无头 sway 中，由 GPU 渲染（RTX 4060，两个 1080p 输出），使用其软件包
自带的配置；运行 3 次取中位数，2026 年 11 月，Mist 0.3（[bench/shells.sh](../../bench/shells.sh)）。*空闲*：一分钟内什么都不发生。
*活动*：每 2 秒切换工作区，每 6 秒打开一个窗口，每 10 秒一条通知。CPU 为单核百分比。

| Shell | 绘制内容 | 内存 (PSS) | GPU 内存 | CPU 空闲 | CPU 活动 |
|---|---|---|---|---|---|
| swaybar (sway 1.12) | 状态栏 | 6 MB | – | 0 % | 0.03 % |
| Waybar 0.15 | 状态栏 | 34 MB | – | 0.03 % | 0.38 % |
| **Mist，照片壁纸** | 顶栏、Dock、灵动岛、桌面小组件、通知、壁纸 | **44 MB** | – | 0.14 % | 0.66 % |
| nwg-panel 0.12 | 状态栏 | 59 MB | – | 0.09 % | 0.23 % |
| **Mist，动态壁纸** | 以上全部，壁纸为 GLSL 动态场景 | 144 MB | 50 MiB | 0.79 % | 1.34 % |
| Ironbar 0.19 | 状态栏 | 158 MB | 9 MiB | 0.35 % | 0.42 % |
| Quickshell 0.3，一个空 `PanelWindow` | 空状态栏 | 161 MB | 6 MiB | 0 % | 0 % |
| Noctalia 5.4 | 状态栏、照片壁纸（以及首次运行对话框） | 192 MB | 60 MiB | 0.10 % | 4.01 % |

**合成器。** 在同一 GPU 上无头运行，1920×1080 60 Hz，运行 5 次
（[bench/compositors.sh](../../bench/compositors.sh)）。屏幕上没有内容时全部为 0 % CPU。

| 合成器 | 内存 (PSS) | CPU，每帧用 CPU 绘制的客户端 | CPU，全屏 OpenGL 客户端 | 每个 OpenGL 帧的 CPU |
|---|---|---|---|---|
| **mist-comp** | 128 MB | **2.2 %** | 1.5 % | 0.25 ms |
| weston 15 | 129 MB | 3.3 % | **0.8 %** | **0.13 ms** |
| labwc 0.20 | 137 MB | 8.1 % | 8.9 % | 1.5 ms |
| sway 1.12 | 129 MB | 33.6 % | 8.3 % | 1.4 ms |

Hyprland 和 niri 没有可由脚本启动的无头模式，因此未列入表中。方法、每次运行、唤醒次数、各进程数据以及之前在
真实会话中的测量：[docs/BENCHMARKS.md](../BENCHMARKS.md)。

</details>

## mist-comp

Mist 自己的 Wayland 合成器，基于 [Smithay]，约 15 000 行 Rust，带登录界面。它运行同一个外壳，并实现了足够多的
Hyprland IPC，使 `hyprctl` 和 Mist 的脚本无需修改即可工作。它仍是实验性的，也是作者在 Hyprland 之外的日常会话。

- **窗口：** Mist 标题栏或应用自带标题栏、圆角和阴影、半透明窗口与面板下的玻璃模糊、Overview
  （`Super + O`）、放大镜、跟随手指的工作区切换、Win + D 显示桌面。
- **能省的工作都省掉：** 只有内容变化的显示器才重绘；只有背后有东西移动时玻璃才重新模糊；鼠标移动只影响它所在的显示器；被遮挡的窗口每秒
  只收到一帧，而不是六十帧。
- **会话：** 通过 logind 使用 DRM / KMS、显示器热插拔、VRR、explicit sync、XWayland、通过门户共享屏幕，约 45
  个协议。崩溃后窗口会回到原来的工作区；`mist-session restart` 无需注销即可加载新版本。
- **测试：** 80 多个运行在无头后端上的嵌套测试，CI 中使用软件渲染器运行。

尚未支持：平铺、撕裂控制、在 NVIDIA 上验证过的直接扫描输出。配置：
[docs/CONFIG.md](../CONFIG.md#compconf-outputs-mist-comp-only)；`mist-comp migrate` 可转换 Hyprland 配置。

## 安装

### 1. 获取

Arch：[packaging/arch/PKGBUILD](../../packaging/arch/PKGBUILD) 构建 `mist-shell-git`。

```bash
git clone https://github.com/wiktor-jozwiak/mist && cd mist/packaging/arch && makepkg -si
```

其他系统从仓库克隆安装。第一个脚本构建 `mistd`（后端），第二个把 `mist-ui-bin`、`mist-wall-bin`、`mist-comp`
和 `mist-try` 放进 `~/.local/bin`：

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
```

```bash
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
```

每个[发布版本](https://github.com/wiktor-jozwiak/mist/releases)都附带预编译二进制文件。

更新：设置 > 更新，或 `scripts/update.sh install <version>`（0.5.0 起）。有本地改动的检出不会被改动。

<details>
<summary>依赖</summary>

<br>

**构建：** `rust`、`pkgconf`、`libxkbcommon`、`pam`、`wayland`、`mesa`；`mist-comp` 还需要 `libinput`、
`libseat`、`libdrm`、`systemd-libs`。

**运行：** `pipewire-pulse`、`wireplumber`、`networkmanager`、`wl-clipboard`、`grim`、`slurp`、`polkit`、
`noto-fonts`、`noto-fonts-emoji`。可选：`ddcutil`（显示器亮度）、`kdeconnect` 或 `android-tools` （手机）、`bluez` 和 `bluez-utils`（蓝牙）、`udisks2`（U 盘）。
各自启用的功能：[docs/CONFIG.md](../CONFIG.md#optional-integrations)。

**字体：** 界面按 SF Pro 设计，但 Mist 不能附带它。没有它时使用 Inter，其次是 Noto Sans。

</details>

### 2. 在窗口里试用

```bash
mist-try
```

整个桌面（它的合成器、顶栏、Dock、灵动岛、小组件）运行在 Hyprland、Sway、GNOME 或 KDE 上的一个窗口里。它有
自己的运行时目录和 D-Bus 会话总线，所以你的通知、托盘和 polkit 代理都保持原样；关掉窗口它就消失了。选项：
`MIST_TRY_SIZE=1600x1000`、`MIST_TRY_KEYBOARD=de`、`MIST_THEME=nord`。

### 3. 把它作为你的桌面

- **在 Hyprland 上：** 在配置中加载 [examples/hyprland/mist.lua](../../examples/hyprland/mist.lua)，并移除其他
  状态栏、通知守护进程和 polkit 代理。
- **在 mist-comp 上：** `native/mist-comp/session/install-session.sh --greeter` 会在登录界面添加 Mist 会话；
  Hyprland 保留。

## 按键与脚本

| 按键 | 功能 | | 按键 | 功能 |
|---|---|---|---|---|
| `Super` | 开始菜单 | | `Super + A` | 通知中心 |
| `Super + Space` | Spotlight | | `Super + V` | 剪贴板历史 |
| `Super + Tab` | 应用切换 | | `Super + .` | 表情 |
| `Super + I` | 控制中心 | | `Super + L` | 锁屏 |
| `Super + Shift + S` | 截图 | | 桌面右键 | 设置 |

一切都可以脚本化：`mist-ui-bin msg mist toggle spotlight`、`mist-ui-bin msg ui stats`。设置保存在
`~/.config/mist/`，每个文件都在 [docs/CONFIG.md](../CONFIG.md) 中说明；日志位于 `~/.cache/mist/ui.log`。

## 开发

```bash
cd native && cargo build --release && cargo test --release
```

每个界面都能离屏渲染，因此无需动正在运行的会话就能检查改动：
`mist-ui-bin --pane-png spotlight 1920 1080 out.png`、`mist-ui-bin --desk-png dir`、
`mist-wall-bin --png out.ppm dunes 1920 1080`（需要 Wayland 显示）。`native/mist-comp/tests/run-all.sh` 在嵌套窗口中运行合成器测试。
更多内容见 [native/README.md](../../native/README.md) 和 [CONTRIBUTING.md](../../CONTRIBUTING.md)。

本页图片来自同样的离屏渲染，使用演示数据：`docs/img/hero.sh`、`docs/img/panels.sh`、`docs/img/gifs.sh`, `docs/img/wallpapers.sh`。

| 路径 | 内容 |
|---|---|
| `native/mist-ui` | 外壳的所有界面 |
| `native/mist-wall` | GPU 壁纸进程 |
| `native/mist-comp` | 合成器、会话与登录界面 |
| `scripts/mistd` | 后端：系统状态、手机、来电、剪贴板、Garmin 同步 |
| `shaders/` | 壁纸与天空着色器 |
| `bench/` | 基准测试工具及其结果 |
| 标签 `legacy-qml` | 最初的 Quickshell 版本 |

## 社区

提问、报告问题、提想法或晒你的桌面：欢迎加入 [Mist Discord 支持服务器](https://discord.gg/KcJAmm2mjm)。

## Star 历史

<a href="https://star-history.com/#wiktor-jozwiak/mist&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date&theme=dark">
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date">
    <img alt="wiktor-jozwiak/mist 的 Star 历史" src="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date" width="100%">
  </picture>
</a>

## 致谢

基于 [Smithay]、[smithay-client-toolkit]、[tiny-skia]、[swash]、[resvg]、[zbus] 和 [Tabler Icons] 构建。
第一个版本运行在 [Quickshell] 上，并以 [Noctalia] 为参考。
AI 编程助手协助项目的开发。

<sub>Mist 与 Apple 没有任何关联。macOS、Dynamic Island、Spotlight 和 SF Pro 是 Apple Inc. 的商标，这里提及它们
只是为了说明设计灵感的来源。</sub>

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
