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

<sub>Native Windows app in Rust (Win32 + Raw Input + tiny-skia) · one small exe · no installer · no network access</sub>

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

- **Lightweight:** one ~1.5 MB executable with no installer or runtime, using about 14 MB of RAM.
- **Works in games:** input is read through Raw Input, so your pet keeps reacting while a fullscreen game has focus.
- **Vector-drawn:** rendered every frame with tiny-skia, with a 2.5D head that follows your cursor.
- **Eleven pets, five colours each:** Corgi, Cat and Capybara for free; Hamster, Axolotl, Penguin, Panda, Bunny, Frog, Fox and Koala with Pro.
- **Now Playing:** headphones, song titles and play/pause/skip for Spotify, Apple Music, YouTube and any other player Windows knows about (Pro).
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
- Works with Spotify, Apple Music, YouTube and YouTube Music in the browser, VLC and any app that shows up in the Windows media flyout. It reads what Windows already knows: no accounts, no logins and no network.

### Keyboard and mouse mirroring

- Your pet's paws tap the matching keys on its own (mirrored) keyboard.
- Each key you press can pop up as a small keycap with its label. This can be turned off.
- One paw follows your mouse, and its buttons light up when you click.
- Three keyboard themes, **Cream**, **Charcoal** and **Sakura**, plus an optional rainbow key sweep.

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

1. Download **`DeskFur-Windows-x64.exe`** from [Releases](https://github.com/Layfate/DeskFur/releases/latest), or `DeskFur-Windows-x64.zip` for the app together with the skin templates.
2. Run it. No installation is needed.
3. Right-click your pet or its tray icon to open the menu: pet, music, size, keyboard theme, behaviour, click-through, position lock, always on top, stream mode and start with Windows.
4. Drag your pet to move it. Its position is remembered.

Settings are saved in `%APPDATA%\DeskFur\config.toml`.

> [!NOTE]
> The release also lists Linux and macOS files. Those builds are placeholders for now: they start and say the platform isn't supported yet. See the [roadmap](#-roadmap).

## 🎮 Gaming and streaming

| Option | What it does |
| :--- | :--- |
| **Click-through** | Toggle with <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd>. While it is on, double-click your pet to turn it off, or hold <kbd>Alt</kbd> to drag or right-click your pet. Launching `DeskFur.exe` again also turns it off and opens the menu. |
| **Restart as administrator** | Games running as administrator hide keystrokes from normal apps. Restart DeskFur elevated to see them. |
| **Stream mode** | Draws your pet on a solid `#00FF00` background for chroma keying in OBS. |
| **Frame rate** | *Smooth* (default) matches your display's refresh rate while animating and drops to 30 fps when idle. *Balanced* caps at 60 fps and *Power saver* at 30 fps. |

## ❓ FAQ

<details>
<summary><b>Windows SmartScreen blocks the app.</b></summary>
<br>
The executable is not code-signed yet. Choose <i>More info → Run anyway</i>, or build it from source.
</details>

<details>
<summary><b>My pet stops reacting in a game.</b></summary>
<br>
The game is likely running as administrator. Use <b>Restart as administrator</b> in the menu.
</details>

<details>
<summary><b>The headphones don't come on when music plays.</b></summary>
<br>
Check that <b>Music → Headphones when music plays</b> is on, and that the player shows up in the Windows volume flyout (the media controls next to the volume slider). Players that don't report to Windows can't be seen. Now Playing needs Pro.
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

**Requirements:** stable Rust 1.80 or newer and, on Windows, the MSVC build tools.

```bash
git clone https://github.com/Layfate/DeskFur.git
cd DeskFur
cargo build --release      # target/release/DeskFur.exe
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
- [ ] Linux (X11)
- [ ] macOS
- [ ] Linux (Wayland)
- [ ] Code-signed Windows builds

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
- Now Playing reads the song title, artist and player name from Windows only to show them. Nothing is stored or sent, and it can be turned off in **Music**.
- Pro keys are verified offline.
- DeskFur makes no network connections.

## 💡 Acknowledgements

- [KuroCat](https://github.com/chanke17/KuroCat): another tiny desktop companion that types along with you. DeskFur's way of drawing the pets and its skin format principles are adapted from it.

## ⭐ Show your support

If DeskFur made your desk a little cuter, give the repo a star. It helps other people find it.

## 📝 License

Released under the [MIT License](LICENSE). Made by [Layfate](https://github.com/Layfate).
