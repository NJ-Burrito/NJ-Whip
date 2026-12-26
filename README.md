<p align="center"><img src="docs/assets/logo.png" alt="The NJ-Whip logo: an N and a J made of a whip" width="96"></p>

<h1 align="center">NJ-Whip</h1>

<h3 align="center">Steer Claude Code with a crack of the whip.</h3>

<p align="center"><a href="README.ar.md">العربية</a> · <a href="https://nj-burrito.github.io/NJ-Whip/">Website</a> · <a href="https://github.com/NJ-Burrito/NJ-Whip/releases/latest/download/NJ-Whip.exe">Download</a></p>

<p align="center">
  <a href="https://nj-burrito.github.io/NJ-Whip/"><img src="docs/assets/hero.gif" alt="NJ-Whip in three beats: the whip appears on the mouse, a swing cracks it and leaves its landing mark, and the instruction is typed into a Claude Code prompt. Then the next whip." width="960"></a>
</p>

<p align="center"><a href="https://nj-burrito.github.io/"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/nj-signature-dark.gif">
  <img src="docs/assets/nj-signature-light.gif" alt="Nader Alzghoul's signature" width="360">
</picture></a></p>

<p align="center">
  <a href="https://github.com/NJ-Burrito/NJ-Whip/releases/latest"><img src="https://img.shields.io/github/v/release/NJ-Burrito/NJ-Whip?label=release&color=8fdcff&labelColor=0a1024" alt="Release"></a>
  <a href="https://github.com/NJ-Burrito/NJ-Whip/actions/workflows/ci.yml"><img src="https://github.com/NJ-Burrito/NJ-Whip/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-8fdcff?labelColor=0a1024" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20and%2011-8fdcff?labelColor=0a1024" alt="Windows 10 and 11">
  <a href="README.ar.md"><img src="https://img.shields.io/badge/English%20%2B%20Arabic-first--class-8fdcff?labelColor=0a1024" alt="English and Arabic"></a>
</p>

**NJ-Whip is a free, open-source whip for Claude Code on Windows, made by [Nader Alzghoul](https://nj-burrito.github.io/) (NJ-Burrito).** Swing it and it cracks: its own sound, its own effect, and one short instruction typed to Claude. One small exe, no installer, no account.

🌐 [Website](https://nj-burrito.github.io/NJ-Whip/) · 🕹️ [Try it in the browser](https://nj-burrito.github.io/NJ-Whip/#room) · ⬇️ [Get it](#get) · ✨ [New in 0.6](#new) · 🎯 [What it does for your work](#work) · 🧵 [The whips](#whips) · 🪟 [The window](#window) · 🪶 [Light on your PC](#light) · 🔒 [Privacy](#privacy)

**Install (PowerShell, one line):**

```powershell
irm https://github.com/NJ-Burrito/NJ-Whip/releases/latest/download/NJ-Whip.exe -OutFile NJ-Whip.exe; Start-Process .\NJ-Whip.exe
```

---

## ⚡ In 10 seconds

- 🎯 **What:** a whip on your mouse. A crack types one short instruction to Claude Code.
- 🧭 **Why:** to steer Claude without stopping to write: faster, harder, careful, happier or focus.
- 🎉 **Fun too:** 15 whips, each with its own sound, effect and landing mark.
- 💸 **Cost:** free, MIT, one exe of about 10 MB. No installer, no account.
- 🔄 **Updates:** About tab, **Check for updates**. It asks GitHub only when you press it.

<a id="get"></a>

## ⬇️ Get it

1. Download **[`NJ-Whip.exe`](https://github.com/NJ-Burrito/NJ-Whip/releases/latest/download/NJ-Whip.exe)** (version 0.6.5, about 10 MB).
2. Run it. The window opens and the NJ logo appears in the tray.
3. Flip the switch to **On**.

- 🖥️ **Needs:** Windows 10 (2004 or later) or Windows 11.
- 🧹 **Remove:** delete the exe. Nothing is installed.
- 🛡️ **SmartScreen:** the exe is not code-signed, so Windows may ask before the first run ("More info", then "Run anyway"). Or [build it yourself](#build).

<a id="new"></a>

## ✨ New in 0.6

**0.6.5:** the window and the combo label use [NJ-Font](https://nj-burrito.github.io/NJ-Font/), built into the exe.

**0.6.4:** the two session choices now cover Opus 5.6, which starts at medium effort: that is **Heavy**.

Version 0.6.0 is a pass over how NJ-Whip looks. What a crack types has not changed. [Latest release](https://github.com/NJ-Burrito/NJ-Whip/releases/latest).

- 🎨 **A new logo and icon:** a new drawing of the N and J monogram, in the tray, the window and the favicon.
- 🪢 **New tips:** Classic has a refined cracker, Cowboy a lasso loop, Drill Sergeant a whistle, Zen a temple bell and Pirate a hook. Chef's pan now holds an egg, and Elephant ends in a tuft of hide.
- 💥 **All 15 crack effects redrawn:** richer particles and stamps.
- 🪟 **A redesigned Settings window:** a large card for the chosen whip, cards for each group of settings, key caps for the hotkeys, and an Arabic layout that reads right to left.
- 🧱 **Cleaner source:** the code is split into modules, and an off-screen frame renderer draws any whip or effect without opening the overlay ([`design/renderer.md`](design/renderer.md)).

<a id="work"></a>

## 🎯 What it does for your work

**A crack is a short message to Claude.** Each whip sends a real instruction in one of five directions.

| # | You | NJ-Whip |
|---|---|---|
| 1 | Press `Ctrl+Alt+Q` | The whip is on your mouse (press again and it drops away) |
| 2 | Wind up one way and snap back, or click, or press `Ctrl+Alt+W` | It cracks: sound, effect, landing mark, heat |
| 3 | Keep working | One message is typed into the window you were in last, then `Enter` |

**The five directions** (Plain pack, Light wording, as typed):

| Direction | It types | Sent | Whips |
|---|---|---|---|
| **Faster** | "Smallest change that works; no extra files, docs or refactors. When it's done and checked, stop and report." | Queued, no `Esc` | Classic, Cowboy, Pirate, Penguin |
| **Harder** | "Before you say done, run a check that exercises the change and show the output; say what you couldn't run." | Queued, no `Esc` | Elephant, Drill Sergeant, Storm |
| **Careful** | "Continue, carefully: read each file and its callers before you change it, state the change in two lines, then proceed." | After `Esc` | Zen, Chef, Vine |
| **Happier** | "Good progress, no rush. If something fails or can't be done, say so plainly with the output, then carry on." | Queued, no `Esc` | Cheerleader, Sauce |
| **Focus** | "Continue only the task I asked for. When it's done and checked, stop and report; list ideas at the end." | After `Esc` | Neon, Ninja, Wizard |

- 📨 **Queued, no `Esc`:** Claude reads the line at its next step. Nothing it is doing is cancelled.
- ✋ **After `Esc`:** Claude stops before its next step. These lines begin with "Continue".
- 💬 **The whole message:** the whip's fun line, then the instruction. Classic with Plain types: *Crack! Straight line, no detours. Smallest change that works; no extra files, docs or refactors. When it's done and checked, stop and report.*
- 🧪 **Honest note:** the wording follows published guidance on steering Claude Code. It has not been measured on live sessions, so there is no speed figure here.

**Six instruction packs**

| Pack | For |
|---|---|
| **Plain** (default) | Any Claude Code. **Light** wording for Haiku or Sonnet, or any model at low effort, **Heavy** for Opus or Fable at medium effort and above. You pick: NJ-Whip cannot see your model |
| **nj-kit** | People who use the [NJ-Kit](https://nj-burrito.github.io/NJ-Kit/) skills |
| **Surgical** | Minimum code, small careful changes |
| **Quiet** | Result first, no narration or recap |
| **Superpowers** | People who use the superpowers plugin |
| **Plan-first** | Pauses Claude and asks for a plan. Every line is sent after `Esc` |

- ✍️ **Your own lines:** add lines per whip, and change the keys a crack sends.
- 🎚️ **Two switches, both off at first:** *Always press Esc first*, and *HARDER adds ultrathink* (that turn costs more).
- 🔄 **Reset Claude:** types `normal mode`, then `Continue.`.

<a id="whips"></a>

## 🧵 The 15 whips

<p align="center"><img src="docs/assets/gallery.png" alt="All 15 whips, each drawn with its own lash, handle and tip." width="900"></p>

**Each whip has its own look, weight, crack sound, effect, landing mark and shout.** The mark fades in 3 seconds.

| Whip | Tells Claude | Weight | Landing mark | Shout |
|---|---|---|---|---|
| **Classic** | Faster | normal | a lash scar | CRACK |
| **Neon** | Focus | light | a ring of light | ZAP |
| **Elephant** | Harder | heaviest | a cracked dent | STOMP |
| **Cowboy** | Faster | a little heavy | a horseshoe | YEEHAW |
| **Cheerleader** | Happier | light | a star | RAH |
| **Sauce** | Happier | heavy | a puddle, plus a trail that fades in 3 s | YUM |
| **Drill Sergeant** | Harder | a little heavy | a bullet hole | HUP |
| **Zen** | Careful | lightest | an ink circle | OM |
| **Ninja** | Focus | light | a cut across the whole screen | SLICE |
| **Pirate** | Faster | heavy | an X | ARR |
| **Chef** | Careful | normal | a fried egg (the tip is a frying pan with an egg) | SIZZLE |
| **Wizard** | Focus | light | a rune | POOF |
| **Vine** | Careful | a little light | leaves and a flower | BLOOM |
| **Penguin** | Faster | a little heavy | a snow pile | HONK |
| **Storm** | Harder | a little heavy | a scorch | BOOM |

- 🪢 **Tips:** Classic has a refined cracker, Cowboy a lasso loop, Drill Sergeant a whistle, Zen a temple bell, Pirate a hook, Chef a pan with an egg and Elephant a tuft of hide.
- 🌀 **A swing has to be a swing.** A lazy back-and-forth only whooshes. Each snap cracks once.
- 🔥 **Heat:** a meter fills with each crack (4 to full), then the screen edges glow in the whip's colour. Never red, no shake.
- 🔢 **Streaks:** crack again in time and a combo label pops up ("STOMP ×3").
- 🔊 **Voices rest:** a whip's own voice clip waits until it has ended plus 1 second before it plays again.
- 🖼️ **Your picture:** any whip can carry your own picture as its tip. It stays on your computer.

<a id="window"></a>

## 🪟 The window

<p align="center"><img src="docs/assets/settings.png" alt="The NJ-Whip window in English: the tab ribbon at the top and the whip picker below it." width="350"> <img src="docs/assets/settings-ar.png" alt="The same window in Arabic: the same layout, with the words in Arabic reading right to left." width="350"></p>

**One small window with five tabs.** Everything is saved as you change it. The header and footer stay put while the content scrolls.

| Tab | What is in it |
|---|---|
| **Whip** | The 15 whips, with the chosen one on a large card. Picking one plays its sound |
| **Message** | The instruction pack and your own lines |
| **Hotkeys** | The keys that call the whip and crack it |
| **Options** | The heat meter, the swing crack, Start with Windows |
| **About** | The version and **Check for updates** |

- 🌍 **English and Arabic:** a sliding EN / عربي switch. Same layout; the Arabic reads right to left.
- 🔄 **Updates:** NJ-Whip asks GitHub for the latest release only when you press **Check for updates**, and installs only when you confirm.
- 🪟 **Closing the window** keeps NJ-Whip in the tray. **Quit** is in the window and in the tray menu.

<a id="light"></a>

## 🪶 Light on your PC

**Built to be light, with older and low-spec PCs in mind.** One exe; the whip is drawn on the CPU.

| Measured | Result |
|---|---|
| Memory, resting in the tray | about 20 MB (working set) |
| CPU, resting in the tray | about 0.5% of one core |
| Where | version 0.3.0, one laptop: Intel i5-1334U, Windows 11 |

- 🧪 **Not tested yet:** an older PC.
- 🎨 **Needs:** OpenGL for the settings window.

<a id="privacy"></a>

## 🔒 Privacy

- 🙅 **No account, no telemetry.**
- 🌐 **One network call:** the update check, and only when you press it.
- 📁 **Settings:** one file, `%APPDATA%\NJ-Whip\config.toml`. Problems show in the window and in `errors.txt` and `hotkeys.txt` beside it.

## 🚧 Known limits

- ⚠️ **A crack types into the window you were in last**, a code editor included.
- 🧪 **Early release:** not every place you type to Claude (VS Code panel, terminal, desktop app, claude.ai/code) has been hand-tested yet.
- 🪟 **Windows only.**
- ⌨️ **Hotkeys:** a hotkey NJ-Whip holds cannot be recorded again while it runs.

<a id="build"></a>

## 🛠️ Build from source

Needs Rust (stable, MSVC) and the Visual Studio C++ Build Tools.

```
cargo build --release
cargo test --release
```

- 📦 **The exe:** `target\release\nj-whip.exe`.
- 🔤 **Fonts:** [NJ-Font](https://nj-burrito.github.io/NJ-Font/) (NJ Sans, NJ Serif Display) is built into the exe, under the SIL Open Font License: `assets/fonts/OFL-NJ-Font.txt`.
- 🧱 **Module layout:** `src/app` (the engine), `src/whipdraw` (lash, handle and one file per tip), `src/effects` (one file per crack effect), `src/render` (layers, glow, heat meter) and `src/ui` (the window).
- 🖼️ **Pictures without the overlay:** the live app types into other windows, so never run it to look at a whip. The off-screen frame renderer in [`design/renderer.md`](design/renderer.md) writes PNG frames and a contact sheet for any whip or effect.
- 🌐 **The website's live whips:** `python web/build.py` builds the same engine to WebAssembly (`docs/assets/nj-whip.wasm`) and copies every sound `src/clips.rs` names.

## 📜 Licence and credits

- ⚖️ **Licence:** MIT, © 2026 NJ-Burrito ([LICENSE](LICENSE)).
- 🔊 **Sounds:** CC0 or CC BY recordings, each credited in [CREDITS.md](CREDITS.md).
- 🏷️ **Independent:** not affiliated with or endorsed by Anthropic. "Claude" and "Claude Code" are trademarks of Anthropic.

## 🧰 More free tools by NJ-Burrito

| Tool | What it does | Links |
|---|---|---|
| **QA-Wrap** | Browser extension: records a test session and writes the bug report | [Site](https://nj-burrito.github.io/QA-Wrap/) · [Code](https://github.com/NJ-Burrito/QA-Wrap) |
| **NJ-Kit** | A working method in 63 skills | [Site](https://nj-burrito.github.io/NJ-Kit/) · [Code](https://github.com/NJ-Burrito/NJ-Kit) |
| **Profile-Wrap** | Plans, writes and checks LinkedIn posts | [Site](https://nj-burrito.github.io/Profile-Wrap/) · [Code](https://github.com/NJ-Burrito/Profile-Wrap) |
| **Business-Wrap** | Arabic and English requirements documents from evidence, exported to PDF and DOCX | [Site](https://nj-burrito.github.io/Business-Wrap/) · [Code](https://github.com/NJ-Burrito/Business-Wrap) |
| **NJ-Flush** | A free Windows RAM cleaner | [Site](https://nj-burrito.github.io/NJ-Flush/) · [Code](https://github.com/NJ-Burrito/NJ-Flush) |
| **NJ-Sort** | Keeps your Windows desktop icons where you put them, even after File Explorer restarts | [Site](https://nj-burrito.github.io/NJ-Sort/) · [Code](https://github.com/NJ-Burrito/NJ-Sort) |
| **NJ-Wallpaper** | A light live wallpaper for Windows: your video or picture behind the icons, with a seasonal pet that only pretends | [Site](https://nj-burrito.github.io/NJ-Wallpaper/) · [Code](https://github.com/NJ-Burrito/NJ-Wallpaper) |
| **NJ-Camera** | Webcam effects for Windows: 253 hats, glasses, rooms and looks, several at once, for calls, streams and recordings | [Site](https://nj-burrito.github.io/NJ-Camera/) · [Code](https://github.com/NJ-Burrito/NJ-Camera) |
| **NJ-Font** | Four free font families for Arabic and Latin, built from open fonts | [Site](https://nj-burrito.github.io/NJ-Font/) · [Code](https://github.com/NJ-Burrito/NJ-Font) |
| **Story-Wrap** | Arabic animated story reels | [Site](https://nj-burrito.github.io/story-wrap/) · [Code](https://github.com/NJ-Burrito/Story-Wrap) |
| **Portfolio** | Nader Alzghoul, QA Automation Engineer in Amman, Jordan | [Site](https://nj-burrito.github.io/) |
