<div align="center">

<img src="assets/deskfur.png" alt="DeskFur logo" width="96">

# DeskFur

**A tiny desktop pet (a corgi, cat, capybara and eight more) that sits behind its own little keyboard, mirrors everything you type and click, and puts on headphones when your music plays.**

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
  <img src="https://img.shields.io/badge/Exe-~1.5%20MB-555555?style=flat-square" height="22" alt="About 1.5 MB">
  <img src="https://img.shields.io/badge/Network-none-555555?style=flat-square" height="22" alt="No network access">
</p>

<p>
  <a href="https://github.com/Layfate/DeskFur/releases/latest"><b>Download</b></a> ·
  <a href="https://deskfur.app">Website</a> ·
  <a href="#-custom-skins">Custom skins</a> ·
  <a href="#-build-from-source">Build from source</a> ·
  <a href="#-privacy">Privacy</a> ·
  <a href="https://github.com/Layfate/DeskFur/issues">Report a bug</a>
</p>

<img src="assets/demo_typing.gif" width="266" alt="A tricolor corgi typing, with the keys popping up, then tilting its head at a few Backspaces"> <img src="assets/demo_mouse.gif" width="266" alt="A blue merle corgi moving its mouse along with the pointer, clicking and waving"> <img src="assets/demo_pet.gif" width="266" alt="A fawn corgi being petted, then doing zoomies"><br>
<img src="assets/demo_pickup.gif" width="266" alt="A sable corgi picked up by the pointer: its keyboard and mouse drop away while it dangles, then pop back when it is set down"> <img src="assets/demo_nap.gif" width="266" alt="A red corgi yawning, then falling asleep at its keyboard with a few Zzz">

<sub>Native app in Rust for Windows, macOS and Linux (Win32 / AppKit / X11 + tiny-skia) · one small binary · no network access</sub>

</div>

---

## 📖 Table of contents

- [Highlights](#-highlights)
- [Features](#-features)
- [DeskFur Pro](#-deskfur-pro)
- [Installation](#-installation)
- [Gaming and streaming](#-gaming-and-streaming)
- [FAQ](#-faq)
- [Custom skins](#-custom-skins)
- [Build from source](#-build-from-source)
- [Roadmap](#-roadmap)
- [Contributing](#-contributing)
- [Privacy](#-privacy)
- [Acknowledgements](#-acknowledgements)
- [License](#-license)

## ✨ Highlights

- **Windows, macOS and Linux:** one shared core, with a native window, menu and input layer on each system.
- **Lightweight:** one small executable with no runtime (~1.5 MB on Windows), using about 14 MB of RAM.
- **Works in games:** input is read globally (Raw Input on Windows), so your pet keeps reacting while a fullscreen game has focus.
- **Vector-drawn:** rendered every frame with tiny-skia, with a 2.5D head that follows your cursor.
- **Eleven pets, five colours each:** Corgi, Cat and Capybara for free; Hamster, Axolotl, Penguin, Panda, Bunny, Frog, Fox and Koala with Pro.
- **Now Playing:** headphones, song titles and play/pause/skip for Spotify, Apple Music, YouTube and other players (Pro).
- **Skinnable:** a skin is a small TOML file of colours, shape values and markings.
- **Private:** no network access, and key codes are never stored.

## 🐶 Features

### The pets

Pick a pet from **Pet** in the menu, then one of its five colours from **Pet → *pet* coat**. Every pet has its own ears, face, tail and quirks, and all of them type, click, nap and react the same way.

| Pet | | Colours |
| :--- | :--- | :--- |
| **Corgi** | free | Red (default), Tricolor, Blue Merle (blue eyes), Fawn, Sable |
| **Cat** | free | Tuxedo (default), Orange Tabby, Black (amber eyes), Siamese (blue eyes), Calico |
| **Capybara** | free | Brown (default), Honey, Cocoa, Cream, Smoky |
| **Hamster** | Pro | Golden (default), Cream, Winter White, Black Bear, Cinnamon (ruby eyes) |
| **Axolotl** | Pro | Pink (default), Leucistic, Golden, Wild, Blue |
| **Penguin** | Pro | Classic (default), Little Blue, Chick, Rockhopper, Emperor |
| **Panda** | Pro | Classic (default), Brown, Sakura, Denim, Lavender |
| **Bunny** | Pro | Cream (default), Snow, Grey, Chocolate, Dutch |
| **Frog** | Pro | Leaf (default), Blue Dart, Golden, Tomato, Lilac |
| **Fox** | Pro | Red (default), Arctic, Silver, Fennec (extra big ears), Golden |
| **Koala** | Pro | Grey (default), Brown, Snow, Charcoal, Lilac |

The corgi is red and white, with big ears, a stub tail, and short legs with fluffy white socks and toe-bean paws.

### Now Playing (Pro)

- When music plays, your pet slips on headphones, sways and nods along, and a little note floats up now and then.
- **Music** in the menu shows the current song and has ⏮ Previous, ⏯ Play/Pause and ⏭ Next.
- **Show song titles** pops up a little speech bubble with the title and artist whenever the song changes, and puts the song in the tray tooltip.
- **Windows:** Spotify, Apple Music, YouTube and YouTube Music in the browser, VLC and any app that shows up in the Windows media flyout.
- **macOS:** Spotify and Apple Music (macOS asks once whether DeskFur may control them).
- **Linux:** any MPRIS player: Spotify, Firefox and Chrome tabs, VLC, Rhythmbox, Elisa and more.
- It reads what the system already knows: no accounts, no logins and no network.

### Keyboard and mouse mirroring

- Your pet's paws tap the matching keys on its own (mirrored) keyboard. Its arms have real bones: an upper arm and a forearm that bend at the elbow, and it leans in to reach far keys or the mouse instead of stretching.
- Each key you press can pop up as a small keycap with its label. This can be turned off.
- One paw follows your mouse, and its buttons light up when you click.
- Three keyboard themes, **Cream**, **Charcoal** and **Sakura**, with sculpted keycaps in a recessed plate.
- **RGB lighting** (Keyboard → RGB lighting): a rainbow flows across the keys, glows between them, lights the front light bar and spills onto the desk. It fades smoothly on and off, flashes the keys you press, and dims to a slow breathing glow while your pet naps. There is also an optional rainbow key sweep.

### Reactions

| When you… | Your pet… |
| :--- | :--- |
| type | taps the matching keys, each paw staying on its own side |
| hold 3 or 4 keys | lifts one or both back paws onto the extra keys |
| type fast | narrows its eyes, perks its ears and wags harder |
| move the cursor | turns its head and eyes to watch it |
| shake the cursor quickly | plays chase |
| hover back and forth over its head, or click it | gets petted |
| click rapidly (8 times in about a second) | does zoomies |
| drag it | drops its keyboard and dangles; set it down and it lands with a happy squint as the keyboard pops back in |
| press Backspace a few times quickly | tilts its head, puzzled, with a little "?" |
| leave it alone for a while | gives a big sleepy yawn now and then |
| stay idle (2 minutes by default) | yawns, then naps on the keyboard. **Behaviour → Nap** sets 1, 2, 5 or 10 minutes, or Never |

## 💛 DeskFur Pro

DeskFur is MIT licensed and always will be. **Pro** is a one-time **₱199** that unlocks the eight extra pets (with all their colours) and Now Playing in the official download, and supports the project.

1. Get it from [deskfur.app](https://deskfur.app/#pricing) (or **Get DeskFur Pro…** in the menu). Your key arrives right after paying.
2. Choose **Activate Pro (paste key)** in the menu and paste the key.

Keys are checked offline with a signature, so activating needs no internet and DeskFur still makes no network connections.

## 📥 Installation

Download from [Releases](https://github.com/Layfate/DeskFur/releases/latest):

| System | File | How |
| :--- | :--- | :--- |
| **Windows 10 / 11** | `DeskFur-Windows-x64.exe` | Run it. No installation is needed. (`.zip` = app + skin templates.) |
| **macOS 11+** (Apple Silicon and Intel) | `DeskFur-macOS-universal.zip` | Unzip, move **DeskFur.app** to Applications, then right-click it → **Open** the first time (it isn't notarized yet). Allow **Input Monitoring** when asked so your pet can see your keys. |
| **Linux** (x86_64, ARM64) | `.deb` or `.tar.gz` | `sudo apt install ./DeskFur-Linux-amd64.deb`, or unpack the `.tar.gz` and run `./install.sh` (no sudo). |

Then right-click your pet (or click its tray / menu bar icon) to open the menu: pet, music, size, keyboard theme, behaviour, click-through, position lock, always on top, stream mode and start at login. Drag your pet to move it; its position is remembered.

Settings are saved in `%APPDATA%\DeskFur\config.toml` (Windows), `~/Library/Application Support/DeskFur/config.toml` (macOS) or `~/.config/deskfur/config.toml` (Linux).

<details>
<summary><b>Linux notes: X11, Wayland and dialogs</b></summary>
<br>

- **X11:** everything works out of the box. Without a compositor the pet still shows, with crisp instead of soft edges.
- **Wayland** (GNOME, KDE, Sway, Hyprland…): DeskFur runs through XWayland. Wayland keeps keys typed into other apps private, so to let your pet type along, run `sudo usermod -aG input $USER` and log in again. Everything else works without it.
- Dialogs (messages, the skin file picker) use `zenity` or `kdialog` if one is installed.
- There is no tray icon on Linux: right-click your pet for the menu, or start DeskFur again to bring the menu up.
</details>

## 🎮 Gaming and streaming

| Option | What it does |
| :--- | :--- |
| **Click-through** | Toggle with <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> (<kbd>⌃</kbd><kbd>⌥</kbd><kbd>⇧</kbd><kbd>D</kbd> on a Mac). While it is on, double-click your pet to turn it off, or hold <kbd>Alt</kbd> / <kbd>⌥ Option</kbd> to drag or right-click your pet. Launching DeskFur again also turns it off and opens the menu. |
| **Restart as administrator** | Windows only: games running as administrator hide keystrokes from normal apps. Restart DeskFur elevated to see them. |
| **Stream mode** | Draws your pet on a solid `#00FF00` background for chroma keying in OBS. |
| **Frame rate** | *Smooth* (default) matches your display's refresh rate while animating and drops to 30 fps when idle. *Balanced* caps at 60 fps and *Power saver* at 30 fps. |

## ❓ FAQ

<details>
<summary><b>Windows SmartScreen blocks the app.</b></summary>
<br>
The executable is not code-signed yet. Choose <i>More info → Run anyway</i>, or build it from source.
</details>

<details>
<summary><b>macOS says DeskFur can't be opened.</b></summary>
<br>
DeskFur isn't notarized by Apple yet. Right-click <b>DeskFur.app</b> → <b>Open</b> → <b>Open</b>. On macOS 15 and later, open it once, then go to <b>System Settings → Privacy &amp; Security</b> and click <b>Open Anyway</b>.
</details>

<details>
<summary><b>My pet doesn't type along on macOS.</b></summary>
<br>
Turn DeskFur on in <b>System Settings → Privacy &amp; Security → Input Monitoring</b>, then quit DeskFur from its menu bar icon and open it again.
</details>

<details>
<summary><b>My pet doesn't type along on Linux (Wayland).</b></summary>
<br>
Run <code>sudo usermod -aG input $USER</code>, then log out and back in. Wayland only lets apps that can read the input devices see keys typed into other windows.
</details>

<details>
<summary><b>My pet stops reacting in a game.</b></summary>
<br>
The game is likely running as administrator. Use <b>Restart as administrator</b> in the menu.
</details>

<details>
<summary><b>The headphones don't come on when music plays.</b></summary>
<br>
Check that <b>Music → Headphones when music plays</b> is on. On Windows, the player must show up in the volume flyout (the media controls next to the volume slider); on macOS it works with Spotify and Apple Music; on Linux with any MPRIS player. Now Playing needs Pro.
</details>

<details>
<summary><b>I don't want my keys visible on stream.</b></summary>
<br>
Turn off <b>Keyboard → Show typed keys</b>.
</details>

## 🎨 Custom skins

A skin is a TOML file. Start from a template in [`skins/`](skins) (one per built-in colour, e.g. [`corgi.toml`](skins/corgi.toml) or [`cat_calico.toml`](skins/cat_calico.toml)), then load it with **Pet → Import skin…** or drop the file onto your pet.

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

- Only `format_version`, `name` and `palette.body` are required. `species` defaults to `corgi`; skins for Pro pets need Pro.
- Numeric values are clamped to their allowed range (listed in the template comments), and unknown fields are ignored.
- Invalid types, colours or missing required fields are rejected with a clear error message.
- Extra `shape` styles go beyond the built-ins: `tail_style = "curl"` or `"plume"`, `face = "urajiro"`, `chest = "bib"` and `brows = true`.
- Optional `[[regions]]` (closed Bézier shapes) and `[[marks]]` (polygons or strokes) add markings to a part: `head`, `skull`, `muzzle`, `body`, `tail`, `ear_l` or `ear_r`. Markings move with their part.

## 🔧 Build from source

**Requirements:** stable Rust 1.80 or newer and, on Windows, the MSVC build tools. Linux and macOS need nothing else (no system libraries).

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
└── assets/                 # README images
```

</details>

## 🧭 Roadmap

- [x] Windows app: rig, animations, reactions, tray menu
- [x] Skin system with five built-in coats and custom TOML skins
- [x] Ten more pets: cat, capybara, hamster, axolotl, penguin, panda, bunny, frog, fox and koala
- [x] Five colours for every pet (55 built-in coats)
- [x] Now Playing: headphones and music controls
- [x] Release builds with a size check (the exe must stay under 2 MiB)
- [x] Linux (X11, and Wayland through XWayland)
- [x] macOS (Apple Silicon and Intel)
- [x] Boned arms with elbows, and an RGB keyboard backlight (0.6.0)
- [ ] Native Wayland window (layer-shell)
- [ ] Code-signed Windows builds and a notarized macOS app

## 🤝 Contributing

Issues and pull requests are welcome. Before opening a PR, run:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

CI runs both on Windows, Linux and macOS. For changes to the pets' artwork, see [`art/README.md`](art/README.md).
The demo GIFs at the top are rendered from the real animation code: `sh tools/demo_gifs.sh` (needs ffmpeg) rebuilds them.
A longer HD showcase (1920 x 1200, every feature and pet) comes from the same code: see `crates/core/examples/demo_video.rs`.

## 🔒 Privacy

- Key codes are only used to choose a paw and highlight a key for the current frame. They are never stored, logged or transmitted.
- When **Show typed keys** is on (the default), each key label is displayed for about a second and then discarded. Turn it off before typing passwords on stream or during screen sharing.
- The only statistic is an in-memory "keys this session" counter, which can be disabled.
- Now Playing reads the song title, artist and player name from the system only to show them. Nothing is stored or sent, and it can be turned off in **Music**.
- Pro keys are verified offline.
- DeskFur makes no network connections.

## 💡 Acknowledgements

- [KuroCat](https://github.com/chanke17/KuroCat): another tiny desktop companion that types along with you. DeskFur's way of drawing the pets and its skin format principles are adapted from it.

## ⭐ Show your support

If DeskFur made your desk a little cuter, give the repo a star. It helps other people find it.

## 📝 License

Released under the [MIT License](LICENSE). Made by [Layfate](https://github.com/Layfate).
