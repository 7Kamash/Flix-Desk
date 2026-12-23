**English** · [العربية](README.ar.md)

<p align="center"><img src="docs/readme/en/cover.webp" alt="GlassBar over a desktop with its clock, prayer times and taskbar" width="860"></p>

<h1 align="center">GlassBar</h1>
<p align="center"><b>The look of Windows 11, from one place.</b><br>Taskbar, Start menu, notifications, File Explorer, the desktop, a dock, a control center, a notch and your batteries, in one small program.</p>

<div align="center">

| 11 parts | 12 clocks | 51 ready-made themes | 1 file to install |
|:---:|:---:|:---:|:---:|
| each has its own switch | on the desktop, with dates, prayers and verses | by the Windhawk community | about 10 MB, no administrator needed |

[![Version](https://img.shields.io/github/v/release/Sattout-Flix/GlassBar?style=for-the-badge&label=Version&color=ff7a00&labelColor=11141c)](https://github.com/Sattout-Flix/GlassBar/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Sattout-Flix/GlassBar/total?style=for-the-badge&label=Downloads&color=ff7a00&labelColor=11141c)](https://github.com/Sattout-Flix/GlassBar/releases)
![Windows 11](https://img.shields.io/badge/Windows-11-ff7a00?style=for-the-badge&labelColor=11141c)
[![License](https://img.shields.io/badge/License-GPL--3.0-ff7a00?style=for-the-badge&labelColor=11141c)](LICENSE)

### [⬇ Download GlassBar-Setup.exe](https://github.com/Sattout-Flix/GlassBar/releases/latest/download/GlassBar-Setup.exe)

</div>

> [!IMPORTANT]
> Download GlassBar only from this repository's [Releases](https://github.com/Sattout-Flix/GlassBar/releases). The setup is not signed with a paid certificate, so Windows SmartScreen may say it doesn't know it: *More info*, then *Run anyway*. Every release is built on GitHub from the code you see here, and [you can check that](#is-it-really-this-code).

## What it does

### Taskbar

Height, icon size and button width to the pixel. Fully clear, frosted, or as Windows has it, with any tint. The Windows logo and the search glass each take a color of their own, animations included.

<p align="center"><img src="docs/readme/en/taskbar.webp" alt="The taskbar page of GlassBar" width="860"></p>

### Start menu, notifications and Windows Settings

Ready-made themes for each, or your own rules, element by element.

### File Explorer

Acrylic, Mica or a clear blur behind folder windows, with a color for the dark and one for the light mode.

### The desktop

A clock in 12 looks, the Hijri and Gregorian date, prayer times for your city, the adhkar and a verse from the Quran, right on your wallpaper and under your windows. Every piece has its own size, transparency and blur, sits where you drag it, and shows on the screens you choose.

The first look is glass: tall numbers that reach down to the hills and trees of your own wallpaper and stand behind them. GlassBar finds the skyline by itself, and does it again when you change the picture.

<p align="center"><img src="docs/readme/en/desktop.webp" alt="Clock, date, prayer times, adhkar and a verse on the desktop" width="860"></p>

Move the mouse near the morning or evening adhkar and they open up: play, pause and volume, recited by Mishary Alafasy.

<p align="center"><img src="docs/readme/en/adhkar.webp" alt="The adhkar with their play button and volume" width="860"></p>
<p align="center"><img src="docs/readme/en/desk.webp" alt="The desktop page of GlassBar" width="860"></p>

### Dock

Drag a program, file, folder or link onto it to add it, and off it to remove it, or to leave a shortcut where you drop it. Icons grow under the mouse while the row keeps still. Background, blur, corners and the separator are up to you, and *Move with the mouse* lets you drag the whole dock to any place on the screen.

<p align="center"><img src="docs/readme/en/dock.webp" alt="The dock page of GlassBar" width="860"></p>

### Control center

Glass tiles in the place of Windows' quick settings, in the manner of iOS: Wi-Fi, Bluetooth, hotspot, airplane mode, do not disturb, the music that plays, brightness, sound, lock, screenshot and power. They open from the same place by the clock, or with Win + A. Pick the color, the blur and the size, and press Edit controls to move the tiles, change their width and height, or take them off, as on a phone.

<p align="center"><img src="docs/readme/en/control.webp" alt="The control center with its tiles" width="420"></p>

### Notchi

A small black shape at the top of the screen that shows the time or the music, with two eyes that follow your pointer. Move the pointer to it and it opens: music, a Pomodoro timer, water, a shelf for copied texts and files, tasks, a calendar, prayer times, quick controls, reminders, the weather and your notifications. It also tells you when it is time to pray, even while do not disturb is on.

<p align="center"><img src="docs/readme/en/notchi.webp" alt="Notchi, small and open on some of its pages" width="860"></p>

### Batteries

Your wireless mouse, keyboard, headset and controller on the taskbar, with a warning when one runs low.

<p align="center"><img src="docs/readme/en/battery.webp" alt="The batteries page of GlassBar" width="860"></p>

### Five colors

Press one of the five squares on the first page, and the whole window takes its color.

<p align="center"><img src="docs/readme/en/colors.webp" alt="GlassBar's window in its five colors" width="860"></p>

## Install

1. Download [GlassBar-Setup.exe](https://github.com/Sattout-Flix/GlassBar/releases/latest/download/GlassBar-Setup.exe) and open it.
2. Choose the folder and the shortcuts, then *Install*.
3. GlassBar opens. Every part can be switched off by itself, and *Quit* in its tray icon gives you back Windows' own look.

You need Windows 11, 64-bit. GlassBar speaks English and Arabic.

> [!NOTE]
> GlassBar changes Windows' own processes, as Windhawk does, because Windows offers no other way. A Windows update can move things around: a part that no longer fits then says so in its window. A part that was on when a Windows process crashed several times is paused by itself. Some antivirus programs are wary of any program that works like this.

## Updates

When there is a new version, a bar shows up at the top of the window. Nothing is downloaded or installed until you press it.

- **Your settings aren't touched.** They live in `%LOCALAPPDATA%\GlassBar`, away from the program, and a copy is kept in `backup` before every update (the last five).
- **Only a whole file is used.** Its size and SHA-256 have to match what the release says.
- **There is a way back.** If the new version doesn't start within a minute, the old one is put back with your settings and says so.

You can switch looking for updates off on the *Program* page.

## Privacy

No account, no ads, and nothing about you is collected. Texts you copy stay in Notchi's memory only, and notifications never leave your computer. GlassBar only goes online for what you use:

| For | Goes to |
|---|---|
| New versions | github.com |
| A file that fits your build of Windows | msdl.microsoft.com |
| Prayer times, and finding your city | api.aladhan.com, geocoding-api.open-meteo.com |
| The weather on Notchi's page | api.open-meteo.com |
| Listening to verses and adhkar (kept afterwards) | cdn.islamic.network, everyayah.com, archive.org |
| Corsair's iCUE file, only if you ask for it | corsairofficial.github.io |

## Is it really this code?

Each release comes with `SHA256SUMS.txt` and a signed record of the GitHub run that built it. With the [GitHub CLI](https://cli.github.com):

```
gh attestation verify GlassBar-Setup.exe -R Sattout-Flix/GlassBar
```

The DLLs in `native/out` were built beforehand from the sources in `native`, except `ExplorerBlurMica.dll`, which is its author's own file.

## Build it yourself

You need [Rust](https://rustup.rs) (msvc), the Visual Studio Build Tools with a Windows SDK, [Node.js](https://nodejs.org) and Git Bash.

```bash
git clone https://github.com/Sattout-Flix/GlassBar.git
cd GlassBar
./build.sh        # makes GlassBar-Setup.exe
cargo test
```

To rebuild the DLLs too: `native/build.sh` with [llvm-mingw](https://github.com/mstorsjo/llvm-mingw), and `native/build-logo.bat` with the Build Tools.

| Folder | What is in it |
|---|---|
| `src` | The program (Rust and [Tauri](https://tauri.app)): engine, settings, updates, dock, control center, Notchi, batteries |
| `ui` | Its window; `ui/desk`, `ui/control` and `ui/notch` are the desktop, the control center and Notchi |
| `native` | What runs inside Windows' own processes (C++) |
| `installer` | The setup and the uninstaller |
| `.github` | Tests and releases |

**A new release:** `node .github/release.js version 1.3.0`, write what is new in `ui/news.json`, commit, then push a tag `v1.3.0`. GitHub tests it, builds it and publishes it, and every GlassBar finds it.

## Credits

GlassBar stands on the work of these people. Thank you.

| Who | What |
|---|---|
| [m417z](https://github.com/m417z) and [Windhawk](https://windhawk.net) | The mods *Taskbar height and icon size*, *Start Menu Styler*, *Notification Center Styler* and *Settings Styler* ([windhawk-mods](https://github.com/ramensoftware/windhawk-mods), GPL-3.0), and Windhawk itself, whose way of running mods GlassBar follows |
| [TranslucentTB](https://github.com/TranslucentTB/TranslucentTB) | How the taskbar becomes clear (GPL-3.0) |
| [Maplespe](https://github.com/Maplespe) | [ExplorerBlurMica](https://github.com/Maplespe/ExplorerBlurMica), the look of File Explorer, unchanged (LGPL-3.0) |
| [Battery Hub](https://github.com/battery-hub/battery-hub) | How the devices of many makers tell their battery level (MIT) |
| [Tsuda Kageyu](https://github.com/TsudaKageyu) | [MinHook](https://github.com/TsudaKageyu/minhook) (BSD-2-Clause) |
| [Tauri](https://github.com/tauri-apps/tauri) | The window (MIT or Apache-2.0) |
| [DelSkayn](https://github.com/DelSkayn) and [QuickJS-ng](https://github.com/quickjs-ng/quickjs) | [rquickjs](https://github.com/DelSkayn/rquickjs) and QuickJS (MIT) |
| [Martin Storsjö](https://github.com/mstorsjo) | [llvm-mingw](https://github.com/mstorsjo/llvm-mingw), which builds the modules |
| [Winstep Nexus](https://www.winstep.net/nexus.asp) | The idea of how a dock should feel. None of its code or pictures are in here |
| [Omnibus-Type](https://github.com/Omnibus-Type/Archivo), [Amiri](https://github.com/aliftype/amiri), [Noto](https://github.com/notofonts/arabic), [SIL](https://software.sil.org/scheherazade/) | The fonts Archivo, Amiri Quran, Noto Naskh Arabic and Scheherazade New (OFL-1.1) |
| Apple's iOS and Aya Notch | The ideas of the control center and of Notchi. None of their code or pictures are in here |
| [RustyFiles](https://github.com/gelenmedya/rustyfiles) | The shape of this page |

**The Quran, the adhkar and the prayers**

| Who | What |
|---|---|
| Mishary Rashid Alafasy | The recitation of the adhkar, from the [Internet Archive](https://archive.org/details/sheikh-mishary-rashid-alafasy-azkar). It isn't part of GlassBar: it is fetched when you press play |
| [Tanzil](https://tanzil.net) and [Al Quran Cloud](https://alquran.cloud) | The text of the Quran |
| Saheeh International | The English translation |
| King Fahd Glorious Quran Printing Complex | Al-Tafsir al-Muyassar |
| [Islamic Network](https://islamic.network) and [EveryAyah](https://everyayah.com) | The verses by 46 reciters |
| [AlAdhan](https://aladhan.com) and [PrayTimes](https://praytimes.org) | Prayer times, and how they are calculated |
| [Hisn al-Muslim](https://hisnmuslim.com) | The text of the adhkar |
| [Open-Meteo](https://open-meteo.com) | Finding your city, and the weather (CC BY 4.0) |

<details>
<summary><b>The makers of the ready-made themes</b></summary>

From the styling guides for the [Start menu](https://github.com/ramensoftware/windows-11-start-menu-styling-guide), the [notification center](https://github.com/ramensoftware/windows-11-notification-center-styling-guide) and [Settings](https://github.com/ramensoftware/windows-11-settings-styling-guide):

| Who | Themes |
|---|---|
| [Ali Cool](https://github.com/AliCool412) | Borderless (Start menu); Borderless (Notifications) |
| [asev](https://github.com/lunar-os) | RosePine (Start menu) |
| [BBmaster123](https://github.com/bbmaster123) | Windows10 (Start menu) |
| [es](https://github.com/eugenesvk) | Densy (Notifications); Densy (Windows Settings) |
| [FireBlade](https://github.com/FireBlade211) | Blue (Windows Settings) |
| [Guido Lamanna](https://github.com/guidolamanna) | FrostyGlass (Start menu); FrostyGlass (Notifications) |
| [Ian Div](https://github.com/iandiv) | Windows11 Metro10 (Start menu) |
| [jonas-usx](https://github.com/jonas-usx) | OnlySearch (Start menu) |
| [kaoshipaws](https://k4oshi.top/) | SideBySide (Start menu) |
| [Link Vegas](https://github.com/linkvegas12) | Translucent Settings11 (Windows Settings) |
| [Lockframe](https://github.com/Lockframe) | Fluent2Inspired, Windows10X (Start menu) |
| [m417z](https://github.com/m417z) | NoRecommendedSection, SideBySide, SideBySide2, SideBySideMinimal, FullScreen (Start menu) |
| [MohsinHasanPc](https://github.com/mohsinhasanpc) | LiquidGlass (Start menu) |
| [Nathaniel4JC](https://github.com/Nathaniel4JC) | WindowGlass (Start menu); WindowGlass (Notifications); WindowGlass (Windows Settings) |
| [Nimai-HK](https://github.com/Nimai-HK) | LayerMicaUI (Start menu); LayerMicaUI (Notifications); StoreFrame11 (Windows Settings) |
| [Olivia](https://github.com/OliviaIsTyping) | SideBySideMinimal (Start menu) |
| [OsamaJT](https://github.com/OsamaHJT) | Oversimplified&Accentuated (Start menu); Oversimplified&Accentuated (Notifications) |
| [PhantomNimbi](https://github.com/PhantomNimbi) | LiquidGlass, Command Center (Start menu); Fluid, LiquidGlass (Notifications) |
| [Pyxisynth](https://github.com/dreamsynth) | SideBySide2 (Start menu) |
| [Sand216](https://github.com/Sand216) | LegacyFluent, Fluid (Start menu); Unified, 10JumpLists (Notifications) |
| [Tails](https://github.com/milestprower92) | SunValley, 21996 (Start menu); ClassicSearchBar (Windows Settings) |
| [TheGamer1445891](https://github.com/TheGamer1445891) | BetterControl11 (Notifications) |
| [TheRealCisWhiteMale](https://github.com/TheRealCisWhiteMale) | TintedGlass (Start menu); TintedGlass (Notifications) |
| [Undisputed00x](https://github.com/Undisputed00x) | TranslucentStartMenu (Start menu); TranslucentShell (Notifications) |
| [VIN STAR](https://github.com/vinstartheme) | Down Aero, Everblush, UniMenu (Start menu) |
| [WasiXGamer](https://github.com/wasixgamer) | OS26 Tahoe Glass (Notifications); OLED (Windows Settings) |
| [Y2K4](https://github.com/y2k04) | Windows11 Metro10Minimal (Start menu) |
| [ZoraizLajwer](https://github.com/ZoraizLajwer) | Matter (Notifications) |

</details>

Is something of yours in here with the wrong name, or without one? [Say so](https://github.com/Sattout-Flix/GlassBar/issues) and it will be put right.

## License

[GPL-3.0](LICENSE), as the mods it is built from. The other licenses are in [`installer/licenses`](installer/licenses).

GlassBar has no ties to Microsoft, Windhawk, Winstep, Corsair or any other maker named here. The pictures show GlassBar's own pages over a drawn wallpaper.
