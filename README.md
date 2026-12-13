<div align="center">

<img src="assets/deskfur.png" alt="DeskFur logo" width="96">

# DeskFur

**A desktop pet that types, clicks and listens along with you.**<br>
Eleven animated pets, each at its own keyboard, mirroring your input in real time. Native, about 1.5 MB, no network access.

<p>
  <a href="https://github.com/Layfate/DeskFur/releases/latest"><img src="https://img.shields.io/github/v/release/Layfate/DeskFur?style=flat-square&label=Release&color=1f6feb" height="22" alt="Latest release"></a>
  <a href="https://github.com/Layfate/DeskFur/releases"><img src="https://img.shields.io/github/downloads/Layfate/DeskFur/total?style=flat-square&label=Downloads&color=2ea44f" height="22" alt="Total downloads"></a>
  <a href="https://github.com/Layfate/DeskFur/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Layfate/DeskFur/ci.yml?branch=main&style=flat-square&label=CI" height="22" alt="CI status"></a>
  <a href="https://github.com/Layfate/DeskFur/stargazers"><img src="https://img.shields.io/github/stars/Layfate/DeskFur?style=flat-square&label=Stars&color=e3b341" height="22" alt="Stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Layfate/DeskFur?style=flat-square&label=License&color=8957e5" height="22" alt="MIT license"></a>
</p>

<p>
  <img src="https://img.shields.io/badge/Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white" height="22" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/macOS%2011%2B-000000?style=flat-square&logo=apple&logoColor=white" height="22" alt="macOS 11 or later">
  <img src="https://img.shields.io/badge/Linux-FCC624?style=flat-square&logo=linux&logoColor=black" height="22" alt="Linux">
  <img src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white" height="22" alt="Rust">
</p>

<p>
  <a href="https://github.com/Layfate/DeskFur/releases/latest"><b>Download</b></a> ·
  <a href="https://deskfur.vercel.app">Website</a> ·
  <a href="#custom-skins">Custom skins</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="https://github.com/Layfate/DeskFur/issues">Report a bug</a>
</p>

<img src="assets/demo_typing.webp" width="266" alt="A tricolor corgi typing on a charcoal keyboard with RGB lighting, keycaps popping up, then tilting its head at a few Backspaces"> <img src="assets/demo_mouse.webp" width="266" alt="An orange tabby cat moving its mouse along with the pointer, clicking and waving, at a cream keyboard"> <img src="assets/demo_pet.webp" width="266" alt="A sakura panda at a sakura keyboard being petted, then doing zoomies"><br>
<img src="assets/demo_pickup.webp" width="266" alt="An arctic fox picked up by the pointer: its charcoal keyboard and mouse drop away while it dangles, then return when it is set down"> <img src="assets/demo_music.webp" width="266" alt="A honey capybara putting on headphones and swaying to music, then typing"> <img src="assets/demo_nap.webp" width="266" alt="An axolotl yawning and falling asleep at a sakura keyboard while its RGB backlight dims to a slow glow">

<sub>Rendered at 60 fps from the app's own animation code. Native on Windows, macOS and Linux (Win32, AppKit, X11 with tiny-skia).</sub>

</div>

---

## Contents

- [Highlights](#highlights)
- [Features](#features)
- [DeskFur Pro](#deskfur-pro)
- [Installation](#installation)
- [Gaming and streaming](#gaming-and-streaming)
- [FAQ](#faq)
- [Custom skins](#custom-skins)
- [Build from source](#build-from-source)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Privacy](#privacy)
- [Acknowledgements](#acknowledgements)
- [License](#license)

## Highlights

- **Cross-platform.** One shared core with a native window, menu and input layer for Windows, macOS and Linux.
- **Lightweight.** A single executable with no runtime: about 1.5 MB on Windows and about 14 MB of RAM.
- **Works in games.** Input is read globally (Raw Input on Windows), so the pet keeps reacting while a fullscreen game has focus.
- **Vector-rendered.** Drawn every frame with tiny-skia, with a 2.5D head that follows the cursor.
- **Eleven pets, five coats each.** Corgi, Cat and Capybara are free. Hamster, Axolotl, Penguin, Panda, Bunny, Frog, Fox and Koala come with Pro.
- **Now Playing.** Headphones, song titles and media controls for Spotify, Apple Music, YouTube and other players (Pro).
- **Skinnable.** A skin is a small TOML file of colours, shape values and markings.
- **Private.** No network access. Key codes are never stored.

## Features

### Pets

Choose a pet from **Pet** in the menu and a coat from **Pet → *pet* coat**. Each pet has its own ears, face, tail and details; all of them type, click, nap and react the same way.

| Pet | | Coats |
| :--- | :--- | :--- |
| **Corgi** | Free | Red (default), Tricolor, Blue Merle (blue eyes), Fawn, Sable |
| **Cat** | Free | Tuxedo (default), Orange Tabby, Black (amber eyes), Siamese (blue eyes), Calico |
| **Capybara** | Free | Brown (default), Honey, Cocoa, Cream, Smoky |
| **Hamster** | Pro | Golden (default), Cream, Winter White, Black Bear, Cinnamon (ruby eyes) |
| **Axolotl** | Pro | Pink (default), Leucistic, Golden, Wild, Blue |
| **Penguin** | Pro | Classic (default), Little Blue, Chick, Rockhopper, Emperor |
| **Panda** | Pro | Classic (default), Brown, Sakura, Denim, Lavender |
| **Bunny** | Pro | Cream (default), Snow, Grey, Chocolate, Dutch |
| **Frog** | Pro | Leaf (default), Blue Dart, Golden, Tomato, Lilac |
| **Fox** | Pro | Red (default), Arctic, Silver, Fennec (extra-large ears), Golden |
| **Koala** | Pro | Grey (default), Brown, Snow, Charcoal, Lilac |

### Keyboard and mouse

- The pet's paws press the matching keys on its own mirrored keyboard. Each arm is a two-bone rig that bends at the elbow, and the body leans toward distant keys or the mouse.
- Each key press can appear as a small labelled keycap. This can be turned off.
- One paw follows the mouse, and the mouse buttons light up on click.
- Three keyboard themes: **Cream**, **Charcoal** and **Sakura**, with sculpted keycaps in a recessed plate.
- **RGB lighting** (Keyboard → RGB lighting): a rainbow flows across the keys and light bar and onto the desk. It fades in and out, flashes pressed keys, and dims to a slow breathing glow while the pet sleeps. An optional rainbow key sweep is also available.

### Now Playing (Pro)

- While music plays, the pet wears headphones and moves to the beat, with an occasional music note.
- **Music** in the menu shows the current track with Previous, Play/Pause and Next.
- **Show song titles** displays the title and artist when the track changes and adds them to the tray tooltip.
- **Windows:** Spotify, Apple Music, YouTube and YouTube Music in the browser, VLC, and any app in the Windows media flyout.
- **macOS:** Spotify and Apple Music (macOS asks once for permission to control them).
- **Linux:** any MPRIS player, including Spotify, Firefox and Chrome tabs, VLC, Rhythmbox and Elisa.
- Track information comes from the operating system. No accounts, logins or network access.

### Reactions

| Input | Reaction |
| :--- | :--- |
| Typing | Presses the matching keys, each paw on its own side |
| Holding 3 or 4 keys | Lifts one or both back paws onto the extra keys |
| Typing fast | Narrows its eyes, perks its ears and wags faster |
| Moving the cursor | Turns its head and eyes to follow it |
| Shaking the cursor quickly | Chases it |
| Hovering back and forth over its head, or clicking it | Gets petted |
| Clicking rapidly (8 clicks in about a second) | Does zoomies |
| Dragging it | Drops its keyboard and dangles; lands and the keyboard returns when released |
| Pressing Backspace several times quickly | Tilts its head with a "?" |
| Leaving it alone | Yawns now and then |
| Staying idle (2 minutes by default) | Falls asleep on the keyboard. **Behaviour → Nap** sets 1, 2, 5 or 10 minutes, or Never |

## DeskFur Pro

DeskFur is MIT licensed. **Pro** is a one-time **₱199** purchase that unlocks the eight additional pets with all their coats, plus Now Playing, in the official download.

1. Buy it at [deskfur.vercel.app](https://deskfur.vercel.app/#pricing) or from **Get DeskFur Pro…** in the menu. The key is delivered immediately after payment.
2. Choose **Activate Pro (paste key)** in the menu and paste the key.

Keys are verified offline with a signature. Activation needs no internet connection, and DeskFur makes no network connections.

## Installation

Download from [Releases](https://github.com/Layfate/DeskFur/releases/latest):

| System | File | Steps |
| :--- | :--- | :--- |
| **Windows 10 / 11** | `DeskFur-Windows-x64.exe` | Run it. No installation needed. (The `.zip` adds the skin templates.) |
| **macOS 11+** (Apple Silicon and Intel) | `DeskFur-macOS-universal.zip` | Unzip, move **DeskFur.app** to Applications, then right-click → **Open** the first time (not yet notarized). Allow **Input Monitoring** when prompted. |
| **Linux** (x86_64, ARM64) | `.deb` or `.tar.gz` | `sudo apt install ./DeskFur-Linux-amd64.deb`, or unpack the `.tar.gz` and run `./install.sh` (no sudo). |

Right-click the pet, or click its tray or menu bar icon, to open the menu: pet, music, size, keyboard theme, behaviour, click-through, position lock, always on top, stream mode and start at login. Drag the pet to move it; its position is saved.

Settings are stored in `%APPDATA%\DeskFur\config.toml` (Windows), `~/Library/Application Support/DeskFur/config.toml` (macOS) or `~/.config/deskfur/config.toml` (Linux).

<details>
<summary><b>Linux: X11, Wayland and dialogs</b></summary>
<br>

- **X11:** works out of the box. Without a compositor, edges are crisp instead of soft.
- **Wayland** (GNOME, KDE, Sway, Hyprland): runs through XWayland. Wayland keeps keystrokes in other apps private; to enable typing along, run `sudo usermod -aG input $USER` and log in again. Everything else works without it.
- Dialogs (messages, the skin file picker) use `zenity` or `kdialog` when installed.
- Linux has no tray icon. Right-click the pet for the menu, or launch DeskFur again to open it.
</details>

## Gaming and streaming

| Option | Description |
| :--- | :--- |
| **Click-through** | Toggle with <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> (<kbd>⌃</kbd><kbd>⌥</kbd><kbd>⇧</kbd><kbd>D</kbd> on macOS). While enabled, double-click the pet to disable it, or hold <kbd>Alt</kbd> / <kbd>⌥ Option</kbd> to drag or right-click it. Launching DeskFur again also disables it and opens the menu. |
| **Restart as administrator** | Windows only. Games running as administrator hide keystrokes from normal apps; restart DeskFur elevated to see them. |
| **Stream mode** | Draws the pet on a solid `#00FF00` background for chroma keying in OBS. |
| **Frame rate** | *Smooth* (default) matches the display refresh rate while animating and drops to 30 fps when idle. *Balanced* caps at 60 fps; *Power saver* at 30 fps. |

## FAQ

<details>
<summary><b>Windows SmartScreen blocks the app.</b></summary>
<br>
The executable is not code-signed yet. Choose <i>More info → Run anyway</i>, or build from source.
</details>

<details>
<summary><b>macOS says DeskFur can't be opened.</b></summary>
<br>
DeskFur is not notarized yet. Right-click <b>DeskFur.app</b> → <b>Open</b> → <b>Open</b>. On macOS 15 and later, open it once, then go to <b>System Settings → Privacy &amp; Security</b> and click <b>Open Anyway</b>.
</details>

<details>
<summary><b>The pet doesn't type along on macOS.</b></summary>
<br>
Enable DeskFur in <b>System Settings → Privacy &amp; Security → Input Monitoring</b>, then quit DeskFur from its menu bar icon and reopen it.
</details>

<details>
<summary><b>The pet doesn't type along on Linux (Wayland).</b></summary>
<br>
Run <code>sudo usermod -aG input $USER</code>, then log out and back in. Wayland only exposes keystrokes from other windows to apps that can read the input devices.
</details>

<details>
<summary><b>The pet stops reacting in a game.</b></summary>
<br>
The game is likely running as administrator. Use <b>Restart as administrator</b> in the menu.
</details>

<details>
<summary><b>I don't want keystrokes visible on stream.</b></summary>
<br>
Turn off <b>Keyboard → Show typed keys</b>.
</details>

## Custom skins

A skin is a TOML file. Start from a template in [`skins/`](skins) (one per built-in coat, e.g. [`corgi.toml`](skins/corgi.toml) or [`cat_calico.toml`](skins/cat_calico.toml)), then load it with **Pet → Import skin…** or drop the file onto the pet.

```toml
format_version = 1
name = "Midnight"
species = "cat"      # corgi, cat, capybara, hamster, axolotl, penguin, panda, bunny, frog, fox or koala

[palette]
body = "#3B3F5C"
belly = "#F2EEE8"

[shape]
ear_size = 1.3       # 0.6 to 1.5
tail_style = "plume" # stub, curl or plume
```

- Only `format_version`, `name` and `palette.body` are required. `species` defaults to `corgi`; skins for Pro pets require Pro.
- Numeric values are clamped to their allowed range (listed in the template comments). Unknown fields are ignored.
- Invalid types, invalid colours and missing required fields are rejected with a clear error.
- Additional `shape` styles beyond the built-ins: `tail_style = "curl"` or `"plume"`, `face = "urajiro"`, `chest = "bib"` and `brows = true`.
- Optional `[[regions]]` (closed Bézier shapes) and `[[marks]]` (polygons or strokes) add markings to a part: `head`, `skull`, `muzzle`, `body`, `tail`, `ear_l` or `ear_r`. Markings move with their part.

## Build from source

**Requirements:** stable Rust 1.80 or newer, plus the MSVC build tools on Windows. Linux and macOS need no system libraries.

```bash
git clone https://github.com/Layfate/DeskFur.git
cd DeskFur
cargo build --release      # target/release/DeskFur(.exe)
cargo test --workspace
```

<details>
<summary><b>Project layout</b></summary>

```text
DeskFur/
├── app/                    # DeskFur.exe binary, manifest and icon
├── crates/
│   ├── core/               # platform-independent input model, moods, rig, skins and renderer
│   ├── platform-windows/   # Win32 window, Raw Input, tray icon, menu and Now Playing
│   ├── platform-macos/     # AppKit panel, menu bar icon, event tap, Spotify/Music Now Playing
│   ├── platform-linux/     # X11 window (XWayland too), XInput2/evdev, own menu, MPRIS
│   └── web/                # the core compiled to WebAssembly for the website demo
├── art/                    # SVG paths and 2.5D keyframes (art/species/ for the other pets)
├── skins/                  # skin templates for every built-in coat
└── assets/                 # README images and demo clips
```

</details>

## Roadmap

- [x] Windows app: rig, animations, reactions, tray menu
- [x] Skin system with built-in coats and custom TOML skins
- [x] Ten additional pets: cat, capybara, hamster, axolotl, penguin, panda, bunny, frog, fox and koala
- [x] Five coats for every pet (55 built-in coats)
- [x] Now Playing: headphones and media controls
- [x] Release builds with a size check (the executable must stay under 2 MiB)
- [x] Linux (X11, and Wayland through XWayland)
- [x] macOS (Apple Silicon and Intel)
- [x] Boned arms with elbows, and an RGB keyboard backlight (0.6.0)
- [ ] Native Wayland window (layer-shell)
- [ ] Code-signed Windows builds and a notarized macOS app

## Contributing

Issues and pull requests are welcome. Before opening a pull request, run:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

CI runs both on Windows, Linux and macOS. For artwork changes, see [`art/README.md`](art/README.md).

The demo clips above are rendered from the real animation code; `sh tools/demo_clips.sh` (requires ffmpeg with libwebp) rebuilds them. A longer 1920 × 1200 showcase of every feature and pet comes from `crates/core/examples/demo_video.rs`.

## Privacy

- Key codes are used only to choose a paw and highlight a key for the current frame. They are never stored, logged or transmitted.
- With **Show typed keys** on (the default), each key label is displayed for about a second and then discarded. Turn it off before typing passwords on stream or while screen sharing.
- The only statistic is an in-memory keys-this-session counter, which can be disabled.
- Now Playing reads the track title, artist and player name from the operating system only to display them. Nothing is stored or sent, and it can be turned off in **Music**.
- Pro keys are verified offline.
- DeskFur makes no network connections.

## Acknowledgements

- [KuroCat](https://github.com/chanke17/KuroCat), a desktop companion that types along with you. DeskFur's approach to drawing the pets and the principles of its skin format are adapted from it.

## License

[MIT](LICENSE) © [Layfate](https://github.com/Layfate)
