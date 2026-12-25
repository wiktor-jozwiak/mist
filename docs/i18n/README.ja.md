<div align="center">

<img src="../img/logo.svg" alt="" width="104">

# Mist

**Linux 用の Wayland デスクトップシェルとコンポジター。Rust で書かれ、CPU で描画します。**

[![CI](https://img.shields.io/github/actions/workflow/status/wiktor-jozwiak/mist/ci.yml?branch=main&style=flat-square&label=CI)](../../.github/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/wiktor-jozwiak/mist?style=flat-square&color=3b82f6)](https://github.com/wiktor-jozwiak/mist/releases)
[![Stars](https://img.shields.io/github/stars/wiktor-jozwiak/mist?style=flat-square&color=e2a03f)](https://github.com/wiktor-jozwiak/mist/stargazers)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-8d8590?style=flat-square)](../../LICENSE)
[![Discord](https://img.shields.io/badge/discord-chat-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/4rRabwQTPE)
[![Discord](https://img.shields.io/badge/discord-support-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/KcJAmm2mjm)

[English](../../README.md) · [Polski](README.pl.md) · [Deutsch](README.de.md) ·
[Español](README.es.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

<br>

<img src="../img/desktop-en.webp" alt="Mist のデスクトップ：トップバー、時計、天気・コンディション・ランニングのカード、Dock" width="100%">

<table>
  <tr>
    <td align="center" width="33%"><h3>44 MB</h3><sub>アイドル時のシェル全体のメモリ</sub></td>
    <td align="center" width="33%"><h3>0</h3><sub>シェルプロセス内の OpenGL コンテキスト</sub></td>
    <td align="center" width="33%"><h3>8 / s</h3><sub>アイドル時のウェイクアップ、ポーリングなし</sub></td>
  </tr>
</table>

**[ツアー](#ツアー) · [できること](#できること) · [軽い理由](#軽い理由) · [mist-comp](#mist-comp) ·
[インストール](#インストール) · [キー](#キーとスクリプト) · [開発](#開発)**

</div>

Mist はふたつのプログラムで、どちらも単独で使えます：

| | 何か | どこで動くか |
|---|---|---|
| **シェル**（`mist-ui`、`mist-wall`） | バー、Dock、Dynamic Island、デスクトップウィジェット、検索、コントロールセンター、通知、ロック画面、polkit エージェントをひとつのプロセスで。さらにファイルマネージャー、動画プレーヤー、10 個の小さなアプリ | Hyprland、mist-comp、またはいま使っているデスクトップ上の[ウィンドウ](#2-ウィンドウの中で試す) |
| **コンポジター**（[`mist-comp`](#mist-comp)） | Smithay ベースの Wayland コンポジター、専用のログイン画面つき | Hyprland と並ぶ独立したログインセッション |

見た目は意図して macOS を参考にしています。中身は Linux のデスクトップです。

> [!NOTE]
> Mist はひとりの日常のデスクトップです（Arch / CachyOS、デュアルモニター、NVIDIA）。完成したからではなく、
> 動くから公開しています。コードを読む覚悟をしてください。

## クイックスタート

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
mist-try
```

今のデスクトップ上のウィンドウで丸ごと試せます。閉じれば何も残りません。Arch パッケージと依存関係は[インストール](#インストール)へ。

## 0.6.0 の新機能

- **新しいアプリ 10 個**：写真、書類、マークアップ、メモ、時計、計算機、システムモニター、ディスク使用量、レコーダー、ミラー。
- **自分好みのデスクトップとロック画面**：自由な配置、それぞれ 10 種類の既製スタイル、取り消しできるライブプレビュー。
- **設定を作り直し**：すべてのページがサイドバーにあり、検索は該当する行の位置でページを開きます。
- **静かになったバーとアイランド**：アイコンは必要なときだけ現れ、デスクトップの時計を繰り返しません。

その他の変更：[CHANGELOG.md](../../CHANGELOG.md)（英語）。

## ツアー

### デスクトップ

<div align="center">

<img src="../img/island.webp" alt="Dynamic Island：通知、音量、まもなく雨、次の予定" width="100%">

<sub>Dynamic Island：メディア、タイマー、通話、通知、音量、1 時間以内の雨、次の予定</sub>

</div>

- **トップバーと Dock：** アクティブなアプリ、システムトレイ、ネットワーク、音声。Bluetooth、スマホ、システム負荷は
  必要なときだけ表示されます。固定アプリと実行中のアプリは拡大表示とウィンドウのライブサムネイル付き。
- **時計とガラスのカード：** 天気、Garmin のコンディション、ランニング、音楽、カレンダー、システム、世界時計、
  ToDo 付きメモ、太陽と月、フォトフレーム、機器のバッテリー。Garmin カードはローカルの SQLite ファイルにある
  自分の Garmin Connect データを表示し、一度ログインするまで隠れています（[ガイド](../guides/garmin.md)）。
- **自分のレイアウト：** カードは 8 枚まで、一列でも自由配置でも。10 種類の既製スタイルのほか、色、角、影、時計の
  書体を自分で決められます。デスクトップ全体をセットとして保存できます。
- **アイランド：** ピルをクリックするとカードが開き、もう一度で閉じます。次の予定までカウントダウンし、画面録画の
  経過時間を表示します（クリックで停止）。設定ファイルの誤りは行と列を添えてここに表示されます。

### 天気とライブ壁紙

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/weather.webp" alt="雨の中の天気カードと、その背後のライブの空" width="100%"><br><sub>天気カードの空は、天気と指した時刻に合わせて変わります</sub></td>
    <td width="50%" align="center"><img src="../img/wallpaper.webp" alt="雲の上のクジラ、ライブ壁紙" width="100%"><br><sub>GLSL のライブ壁紙、写真、または現在の天気の空</sub></td>
  </tr>
</table>

<img src="../img/wallpapers.webp" alt="9 枚のライブ壁紙：夕暮れの海、雲上の城、クジラ、キツネとオーロラ、鯉の池、桜、ブラックホール、シンセウェーブ、キノコの村" width="100%">

46 のライブシーン：風景、おとぎ話、夜景。一部は実際の太陽、月、天気に連動します。コンパイルするのは表示中の
シーンだけで、低い GPU 優先度で描くため、ウィンドウを待たせません。[天気](https://open-meteo.com)は Open-Meteo から、アカウント不要。

### パネル

<table>
  <tr>
    <td width="50%" align="center"><img src="../img/panels/start.webp" alt="スタート：検索欄、お気に入りのアプリ、今日のカレンダー、電話" width="100%"><br><sub><b>スタート</b>：アプリ、ファイル、コマンド、今日の予定とスマホ</sub></td>
    <td width="50%" align="center"><img src="../img/panels/spotlight.webp" alt="128*42 に答える Spotlight" width="100%"><br><sub><b>Spotlight</b>：アプリ、ファイル、計算、単位、タイムゾーン、絵文字、ウェブ</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../img/panels/control.webp" alt="コントロールセンター" width="100%"><br><sub><b>コントロールセンター</b>：ネットワーク、Bluetooth、スマホ、音声、ナイトライト</sub></td>
    <td align="center"><img src="../img/panels/calendar.webp" alt="カレンダー" width="100%"><br><sub><b>カレンダー</b>：月表示、予定一覧、新規予定</sub></td>
  </tr>
</table>

ほかにも：アプリスイッチャー、通知センター、クリップボード履歴、絵文字ピッカー、セッションメニュー、Windows 11 風の
ウィンドウスナップ（`Super + Z`）、背景とレイアウトを選べる PAM のロック画面、画面を静止させて撮るスクリーンショット（OCR とカラーピッカー付き）。

### アプリ

<table>
  <tr>
    <td width="33%" align="center"><img src="../img/panels/files.webp" alt="Mist Files：詳細表示のフォルダー" width="100%"><br><sub><b>Mist Files</b>：タブ、プレビュー、賢い検索、USB ドライブ。全アプリのファイル選択ダイアログにもなります</sub></td>
    <td width="33%" align="center"><img src="../img/panels/player.webp" alt="Mist Player：動画の上のコントロール" width="100%"><br><sub>libmpv ベースの <b>Mist Player</b>：チャプター、トラック、MPRIS、ピクチャーインピクチャー</sub></td>
    <td width="33%" align="center"><img src="../img/panels/settings.webp" alt="ライブプレビュー付きの、設定のデスクトップとウィジェットのページ" width="100%"><br><sub><b>設定</b>：すべての項目が 1 つのウィンドウにあり、すぐに反映。デスクトップのライブプレビュー付き</sub></td>
  </tr>
</table>

<div align="center">

<img src="../img/apps.webp" alt="小さなアプリ 6 個：写真、マークアップ、書類、メモ、時計、計算機" width="100%">

<sub>10 個の小さなアプリのうち 6 個。ほかはシステムモニター、ディスク使用量、レコーダー、ミラー</sub>

</div>

### テーマ

<img src="../img/themes.webp" alt="7 つの内蔵テーマで表示した設定ウィンドウ" width="100%">

Mist、Catppuccin、Nord、Gruvbox、Tokyo Night、Rosé Pine、Dracula、または自作の JSON ファイル。ガラス、ウィンドウ、アクセントはシェルでもアプリでもその場で切り替わります。

<div align="center">

<a href="https://youtu.be/mwisDtz0Yd0"><img src="../img/demo-poster.webp" alt="Mist demo video (40 s)" width="720"></a>

<sub>旧バージョンの 40 秒デモ。モニターなしの <code>mist-comp</code> セッションでデモデータを使って録画 · <a href="https://github.com/user-attachments/assets/ed8137a5-daf5-488e-8515-686aa54e6e07">MP4</a></sub>

</div>

## できること

Mist は、ばらばらのプログラム一式を置き換えます：

| これまで | Mist では |
|---|---|
| 通知デーモン、polkit エージェント、画面ロック、アイドルデーモン | 4 つともシェルに内蔵 |
| ファイルマネージャー、動画プレーヤー、設定アプリ | Mist Files、Mist Player、設定 |
| 画像ビューアー、PDF リーダー、スクリーンショット編集 | 写真、書類（poppler が必要）、マークアップ |
| 電卓、システムモニター | 計算機、システムモニター |
| テキストエディター、アラーム付き時計、ディスク分析 | メモ、時計、ディスク使用量 |
| ボイスレコーダー、カメラアプリ | レコーダー、ミラー |
| ポートとデバイスプロファイル用の `pavucontrol` | コントロールセンターの音声ページ |
| Bluetooth エージェント | PIN やコードをダイアログで扱うペアリング（キーボード、スマホ、古いヘッドセット） |
| USB 自動マウント | USB メモリ、SD カード、ディスクを Files で：クリックでマウント、ボタンで取り出し（暗号化は未対応） |
| スマホ連携アプリ | KDE Connect：電池、通知、SMS、連絡先、アイランドでの通話（通話は ADB も可） |
| 手作業の更新 | 設定 > アップデートが新版を導入して検証し、失敗したら戻します（0.5.0 以降） |

UI は**英語、ポーランド語、ドイツ語、スペイン語、フランス語**に対応し、`$LANG` か設定での選択に従います。
言語は [native/assets/i18n](../../native/assets/i18n) の JSON ファイルひとつです。

## 軽い理由

Mist ははじめ、アイドル時に 428 MB と CPU 9.5 % を使う Quickshell の設定でした。そこから次の三つの原則で、
画面ごとに書き直されました。

- **CPU で描く。** `mist-ui` は [tiny-skia] と [swash] で `wl_shm` バッファに描き、変わった部分だけを再描画
  します。NVIDIA では OpenGL コンテキストひとつが最初のピクセルの前に 100〜160 MB を使いますが、`mist-ui` は
  ひとつも持ちません。
- **イベントを待つ。** 状態はコンポジターのソケット、D-Bus、`pactl subscribe`、inotify から届き、隠れた画面は
  何もしません。アイドル時のシェルの起床は毎秒 8 回です。
- **GPU プロセスはひとつだけ、何かを表示している間だけ。** `mist-wall` が動く壁紙、天気カードの空、壁紙
  ギャラリーを描きます。写真の壁紙でそのどれもないときは終了し、写真は `mist-ui` が描きます。

<p align="center"><img src="../img/memory.svg" alt="各シェル単独でのアイドル時メモリ (PSS)。swaybar の 6 MB から Noctalia の 192 MB まで：写真の壁紙の Mist は 44 MB、動く壁紙の Mist は 144 MB" width="100%"></p>

<details>
<summary><b>数値</b>：同じ方法で測ったシェルとコンポジター</summary>

<br>

**シェル。** それぞれを単独で、GPU 上の新しいヘッドレス sway（RTX 4060、1080p 出力 2 つ）で、パッケージ付属の
設定のまま実行。3 回の中央値、2026 年 11 月、Mist 0.3（[bench/shells.sh](../../bench/shells.sh)）。*アイドル*：1 分間何も起きない。
*アクティブ*：2 秒ごとにワークスペース切り替え、6 秒ごとに新しいウィンドウ、10 秒ごとに通知。CPU は 1 コアに
対する % です。

| シェル | 描画するもの | メモリ (PSS) | GPU メモリ | CPU アイドル | CPU アクティブ |
|---|---|---|---|---|---|
| swaybar (sway 1.12) | バー | 6 MB | – | 0 % | 0.03 % |
| Waybar 0.15 | バー | 34 MB | – | 0.03 % | 0.38 % |
| **Mist、写真の壁紙** | バー、Dock、アイランド、デスクトップウィジェット、通知、壁紙 | **44 MB** | – | 0.14 % | 0.66 % |
| nwg-panel 0.12 | バー | 59 MB | – | 0.09 % | 0.23 % |
| **Mist、動く壁紙** | 上記すべて、壁紙は動く GLSL シーン | 144 MB | 50 MiB | 0.79 % | 1.34 % |
| Ironbar 0.19 | バー | 158 MB | 9 MiB | 0.35 % | 0.42 % |
| Quickshell 0.3、空の `PanelWindow` ひとつ | 空のバー | 161 MB | 6 MiB | 0 % | 0 % |
| Noctalia 5.4 | バー、写真の壁紙（と初回起動ダイアログ） | 192 MB | 60 MiB | 0.10 % | 4.01 % |

**コンポジター。** 同じ GPU 上でヘッドレス、1920×1080 60 Hz、5 回
（[bench/compositors.sh](../../bench/compositors.sh)）。画面に何もないときはどれも CPU 0 % です。

| コンポジター | メモリ (PSS) | CPU、毎フレーム CPU で描くクライアント | CPU、全画面の OpenGL クライアント | OpenGL 1 フレームあたりの CPU |
|---|---|---|---|---|
| **mist-comp** | 128 MB | **2.2 %** | 1.5 % | 0.25 ms |
| weston 15 | 129 MB | 3.3 % | **0.8 %** | **0.13 ms** |
| labwc 0.20 | 137 MB | 8.1 % | 8.9 % | 1.5 ms |
| sway 1.12 | 129 MB | 33.6 % | 8.3 % | 1.4 ms |

Hyprland と niri にはスクリプトから起動できるヘッドレスモードがないため、表にありません。方法、各回の結果、
起床回数、プロセスごとの数値、以前の実セッションでの計測は [docs/BENCHMARKS.md](../BENCHMARKS.md) にあります。

</details>

## mist-comp

Mist 独自の Wayland コンポジターで、[Smithay] の上に書かれた約 15 000 行の Rust、ログイン画面付きです。同じ
シェルを動かし、`hyprctl` と Mist のスクリプトがそのまま動くだけの Hyprland IPC に応答します。実験的ですが、
Hyprland と並ぶ作者の日常のセッションです。

- **ウィンドウ：** Mist のタイトルバーまたはアプリ自身のもの、角丸と影、半透明のウィンドウやパネルの下の
  ガラスぼかし、Overview（`Super + O`）、拡大鏡、指に追従するワークスペース切り替え、Win + D でデスクトップ
  表示。
- **省ける仕事はしない：** モニターは、その上で何かが変わったときだけ再描画します。ガラスは、背後のものが
  動いたときだけぼかし直します。マウスの動きが影響するのは、それがあるモニターだけです。他のウィンドウに隠れたウィンドウには、毎秒 60 フレームではなく 1 フレーム
  だけ送ります。
- **セッション：** logind 経由の DRM / KMS、ホットプラグ、VRR、explicit sync、XWayland、ポータル経由の画面共有、
  約 45 のプロトコル。クラッシュ後はウィンドウが元のワークスペースに戻ります。`mist-session restart` は
  ログアウトせずに新しいビルドを読み込みます。
- **テスト：** ヘッドレスバックエンド上のネストしたテスト 80 件超を、CI でソフトウェアレンダラーを使って実行。

未対応：タイル型配置、ティアリング制御、NVIDIA での検証済みダイレクトスキャンアウト。設定は
[docs/CONFIG.md](../CONFIG.md#compconf-outputs-mist-comp-only)。`mist-comp migrate` で Hyprland の設定を変換できます。

## インストール

### 1. 入手する

Arch：[packaging/arch/PKGBUILD](../../packaging/arch/PKGBUILD) が `mist-shell-git` をビルドします。

```bash
git clone https://github.com/wiktor-jozwiak/mist && cd mist/packaging/arch && makepkg -si
```

それ以外の環境ではクローンから。最初のスクリプトが `mistd`（バックエンド）をビルドし、次のスクリプトが
`mist-ui-bin`、`mist-wall-bin`、`mist-comp`、`mist-try` を `~/.local/bin` に置きます：

```bash
git clone https://github.com/wiktor-jozwiak/mist ~/src/mist
```

```bash
~/src/mist/scripts/mistd/install.sh && ~/src/mist/native/install.sh
```

ビルド済みバイナリは各[リリース](https://github.com/wiktor-jozwiak/mist/releases)に添付されています。

更新：設定 > アップデート、または `scripts/update.sh install <version>`（0.5.0 以降）。ローカル変更のあるチェックアウトには触れません。

<details>
<summary>依存関係</summary>

<br>

**ビルド：** `rust`、`pkgconf`、`libxkbcommon`、`pam`、`wayland`、`mesa`。`mist-comp` にはさらに `libinput`、
`libseat`、`libdrm`、`systemd-libs`。

**実行時：** `pipewire-pulse`、`wireplumber`、`networkmanager`、`wl-clipboard`、`grim`、`slurp`、`polkit`、
`noto-fonts`、`noto-fonts-emoji`。任意：`ddcutil`（モニターの明るさ）、`kdeconnect` または `android-tools` （スマホ）、`bluez` と `bluez-utils`（Bluetooth）、`udisks2`（USB ドライブ）。それぞれが有効にする機能：[docs/CONFIG.md](../CONFIG.md#optional-integrations)。

**フォント：** UI は SF Pro を前提に描かれていますが、Mist には同梱できません。ない場合は Inter、次に
Noto Sans を使います。

</details>

### 2. ウィンドウの中で試す

```bash
mist-try
```

デスクトップ全体（コンポジター、バー、Dock、アイランド、ウィジェット）が、Hyprland、Sway、GNOME、KDE の上の
ひとつのウィンドウで動きます。専用のランタイムディレクトリと D-Bus セッションバスを持つので、いまの通知、
トレイ、polkit エージェントはそのままです。ウィンドウを閉じれば何も残りません。オプション：
`MIST_TRY_SIZE=1600x1000`、`MIST_TRY_KEYBOARD=de`、`MIST_THEME=nord`。

### 3. 自分のデスクトップにする

- **Hyprland の場合：** 自分の設定から [examples/hyprland/mist.lua](../../examples/hyprland/mist.lua) を読み込み、
  他のバー、通知デーモン、polkit エージェントを外します。
- **mist-comp の場合：** `native/mist-comp/session/install-session.sh --greeter` がログイン画面に Mist の
  セッションを追加します。Hyprland はそのまま残ります。

## キーとスクリプト

| キー | 動作 | | キー | 動作 |
|---|---|---|---|---|
| `Super` | スタート | | `Super + A` | 通知センター |
| `Super + Space` | Spotlight | | `Super + V` | クリップボード履歴 |
| `Super + Tab` | アプリ切り替え | | `Super + .` | 絵文字 |
| `Super + I` | コントロールセンター | | `Super + L` | ロック |
| `Super + Shift + S` | スクリーンショット | | デスクトップを右クリック | 設定 |

すべてスクリプトから操作できます：`mist-ui-bin msg mist toggle spotlight`、`mist-ui-bin msg ui stats`。設定は
`~/.config/mist/` にあり、各ファイルは [docs/CONFIG.md](../CONFIG.md) で説明されています。ログは
`~/.cache/mist/ui.log` です。

## 開発

```bash
cd native && cargo build --release && cargo test --release
```

どの画面もオフスクリーンで描画できるので、動いているセッションに触れずに変更を確認できます：
`mist-ui-bin --pane-png spotlight 1920 1080 out.png`、`mist-ui-bin --desk-png dir`、
`mist-wall-bin --png out.ppm dunes 1920 1080`（Wayland ディスプレイが必要）。`native/mist-comp/tests/run-all.sh` はコンポジターのテストを
ネストしたウィンドウで実行します。詳しくは [native/README.md](../../native/README.md) と
[CONTRIBUTING.md](../../CONTRIBUTING.md) へ。

このページの画像は同じオフスクリーン描画から、デモデータで作られています：`docs/img/hero.sh`、`docs/img/panels.sh`、`docs/img/gifs.sh`, `docs/img/wallpapers.sh`。

| パス | 内容 |
|---|---|
| `native/mist-ui` | シェルのすべての画面 |
| `native/mist-wall` | GPU の壁紙プロセス |
| `native/mist-comp` | コンポジター、セッション、ログイン画面 |
| `scripts/mistd` | バックエンド：システム情報、電話、通話、クリップボード、Garmin 同期 |
| `shaders/` | 壁紙と空のシェーダー |
| `bench/` | ベンチマークのツールと結果 |
| タグ `legacy-qml` | 最初の Quickshell 版 |

## コミュニティ

質問、不具合、アイデア、デスクトップの画像は [Mist の Discord サポートサーバー](https://discord.gg/KcJAmm2mjm)へ。

## スター履歴

<a href="https://star-history.com/#wiktor-jozwiak/mist&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date&theme=dark">
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date">
    <img alt="wiktor-jozwiak/mist のスター履歴" src="https://api.star-history.com/svg?repos=wiktor-jozwiak/mist&type=Date" width="100%">
  </picture>
</a>

## クレジット

[Smithay]、[smithay-client-toolkit]、[tiny-skia]、[swash]、[resvg]、[zbus]、[Tabler Icons] の上に作られています。
最初のバージョンは [Quickshell] 上で動き、[Noctalia] を参考にしました。
AI コーディングアシスタントが開発を手伝っています。

<sub>Mist は Apple とは無関係です。macOS、Dynamic Island、Spotlight、SF Pro は Apple Inc. の商標であり、デザインの
着想元を説明するためにのみ言及しています。</sub>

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
