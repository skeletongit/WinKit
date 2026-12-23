<div align="center">

<img src="assets/logo.svg" width="112" alt="WinKit logo">

# WinKit

**All the Windows software you need, in one window.**<br>
Tick the boxes, hit `install`, go make some tea.

[Download](../../releases) · [Catalog](#catalog) · [Security](#security) · [Build](#build)

<img src="assets/screenshot.png" width="820" alt="WinKit window: a list of programs with their versions and install modes">

</div>

## Features

| | |
|:--|:--|
| **Batch install** | Pick as many programs as you like. WinKit installs them one after another, silently where the installer allows it |
| **Always up to date** | No versions are hardcoded: WinKit looks up the latest ones at startup |
| **Portable** | Many programs can simply be unpacked into a folder of your choice |
| **Extensions** | Adds extensions to Chrome, Brave, Helium and Firefox |
| **Signature check** | The publisher of 74 programs is verified before anything runs |
| **Installed mark** | Programs you already have are marked `installed` |
| **Updates itself** | When a new version is out, an `[ update ]` button appears at the top |
| **Single file** | About 15 MB, WinKit itself needs no installation |

## Usage

1. Download `WinKit.exe` from [Releases](../../releases) or [build it yourself](#build).
2. Run `WinKit.exe` and allow administrator access, which is required to install programs.
3. Tick what you need. `inst` installs the program, `port` unpacks it into `portable dir`.
4. Click `[ install ]` and watch the `status` column. Whatever fails stays ticked, so another click retries it.

## Catalog

102 programs and 10 browser extensions. "Yes" under Signature means the publisher is verified before the file is used.

<details>
<summary><b>Browsers</b> (8)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **Brave** | Chromium browser with a built-in ad blocker | yes | yes | yes |
| **Firefox** | Mozilla's web browser | yes |  | yes |
| **Google Chrome** | Google's web browser | yes |  | yes |
| **Helium** | Lightweight private Chromium browser with uBlock built in | yes | yes | yes |
| **LibreWolf** | Firefox with privacy settings on and telemetry off | yes | yes |  |
| **Tor Browser** | Anonymous browser over the Tor network, installs to the desktop | yes |  | yes |
| **Vivaldi** | Chromium browser with lots of settings | yes |  | yes |
| **Zen Browser** | Firefox-based browser with vertical tabs and workspaces | yes |  | yes |

</details>

<details>
<summary><b>Chat and remote access</b> (8)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **AnyDesk** | Remote desktop access |  | yes | yes |
| **Discord** | Voice and text chat | yes |  | yes |
| **freshGram** | Telegram fork with customization and plugins |  | yes |  |
| **LocalSend** | Sends files between devices over the local network | yes | yes | yes |
| **RustDesk** | Open-source remote desktop access | yes | yes | yes |
| **TeamSpeak** | Voice chat on your own or public servers, version 6 beta | yes |  | yes |
| **Telegram** | Messenger | yes | yes | yes |
| **Vencord** | Discord mod with plugins and themes | yes |  |  |

</details>

<details>
<summary><b>Media</b> (19)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **Audacity** | Audio editor and recorder | yes |  | yes |
| **Equalizer APO** | System-wide audio equalizer | yes |  |  |
| **foobar2000** | Lightweight audio player | yes |  | yes |
| **GIMP** | Image editor | yes |  | yes |
| **grab.** | Music player from Telegram with search and shared listening | yes |  |  |
| **HandBrake** | Video converter and compressor, needs .NET Desktop 10 | yes | yes | yes |
| **ImageGlass** | Image viewer | yes | yes | yes |
| **Krita** | Drawing and painting | yes |  | yes |
| **LosslessCut** | Fast video trimming without re-encoding |  | yes |  |
| **OBS Studio** | Screen recording and live streaming | yes | yes | yes |
| **Peace** | Friendly interface for Equalizer APO, its installer asks for settings | yes |  | yes |
| **qBittorrent** | Ad-free torrent client | yes |  |  |
| **ShareX** | Screenshots and screen recording | yes | yes |  |
| **Shutter Encoder** | Video and audio converter | yes | yes | yes |
| **SoundCloud RPC** | SoundCloud client with Discord status and no ads | yes |  |  |
| **Soundkeeper** | Keeps the sound card awake: no clicks or cut-off starts |  | yes |  |
| **Spicetify** | Themes and extensions for Spotify, installs the marketplace | yes |  |  |
| **Spotify** | Music streaming | yes |  | yes |
| **VLC** | Video player that opens almost any format | yes | yes | yes |

</details>

<details>
<summary><b>Utilities</b> (13)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **7-Zip** | File archiver | yes |  |  |
| **AutoHotkey** | Hotkey and automation scripts | yes | yes |  |
| **Bitwarden** | Password manager | yes | yes | yes |
| **Everything** | Instant file search across all drives | yes | yes | yes |
| **Filee** | Offline converter for images, documents, video and audio | yes | yes | yes |
| **Notepad++** | Text editor | yes | yes | yes |
| **Obsidian** | Notes stored as Markdown files | yes |  |  |
| **PowerToys** | Microsoft's set of Windows utilities | yes |  | yes |
| **Rufus** | Creates bootable USB drives |  | yes | yes |
| **SumatraPDF** | Fast PDF and e-book reader | yes | yes | yes |
| **TranslucentTB** | Transparent taskbar | yes | yes | yes |
| **Ventoy** | Multiboot USB drive: copy ISO files and boot |  | yes |  |
| **WizTree** | Shows what takes up disk space | yes | yes | yes |

</details>

<details>
<summary><b>Development</b> (9)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **Git** | Version control system | yes | yes | yes |
| **GitHub CLI** | GitHub from the command line | yes | yes | yes |
| **GitHub Desktop** | Git with a proper interface | yes |  | yes |
| **Java 21** | Java for Minecraft mods, servers and other programs, Eclipse Temurin JDK | yes | yes | yes |
| **Node.js** | JavaScript outside the browser, latest LTS release | yes | yes | yes |
| **Python** | Programming language, added to PATH | yes |  | yes |
| **Rust** | The Rust language, installed with rustup | yes |  |  |
| **VS Code** | Microsoft's code editor | yes | yes | yes |
| **Windows Terminal** | Microsoft's terminal with tabs |  | yes |  |

</details>

<details>
<summary><b>Hardware</b> (16)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **AMD Adrenalin** | Drivers and settings for AMD graphics cards | yes |  | yes |
| **Battery Monitor** | Wireless device battery level in the tray | yes |  |  |
| **CPU-Z** | CPU, memory and motherboard details | yes | yes | yes |
| **CRU** | Monitor overclocking and custom resolutions |  | yes |  |
| **CrystalDiskInfo** | SSD and HDD health and temperature | yes | yes | yes |
| **DDU** | Completely removes graphics drivers | yes |  | yes |
| **GPU-Z** | Everything about the graphics card: chip, memory, clocks, sensors |  | yes | yes |
| **HWiNFO** | The most detailed hardware information and monitoring | yes | yes | yes |
| **HWMonitor** | Temperatures, voltages and fan speeds | yes | yes | yes |
| **LatencyMon** | Finds drivers that cause audio crackling and system lag | yes |  | yes |
| **MSI Afterburner** | GPU overclocking and in-game monitoring | yes |  | yes |
| **NGENUITY** | Settings for HyperX devices | yes |  | yes |
| **NGENUITY Legacy** | Older NGENUITY for older HyperX devices | yes |  | yes |
| **NVCleanstall** | Installs the NVIDIA driver without extra components |  | yes | yes |
| **NVIDIA App** | Drivers and settings for NVIDIA graphics cards | yes |  | yes |
| **Profile Inspector** | Hidden NVIDIA driver settings for each game |  | yes |  |

</details>

<details>
<summary><b>Games</b> (9)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **16Launcher** | Minecraft launcher with a mod manager | yes |  |  |
| **CurseForge** | Mods and modpacks for Minecraft and other games, without Overwolf | yes |  | yes |
| **Epic Games** | Epic's game store and launcher | yes |  | yes |
| **Lunar Client** | Minecraft PvP client with an FPS boost | yes |  | yes |
| **Modrinth App** | Minecraft launcher with mods from Modrinth | yes |  | yes |
| **OpenAugustus+** | Minecraft 1.8.9 client, started with a .bat loader |  | yes |  |
| **Prism Launcher** | Minecraft launcher with multiple instances | yes | yes |  |
| **Roblox** | Game platform | yes |  | yes |
| **Steam** | Game store and launcher | yes |  | yes |

</details>

<details>
<summary><b>System</b> (10)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **.NET Desktop 10** | .NET 10 runtime for programs that require it | yes |  | yes |
| **.NET Desktop 8** | .NET 8 runtime for programs that require it | yes |  | yes |
| **Autoruns** | Everything that starts with Windows |  | yes |  |
| **BCUninstaller** | Bulk uninstaller that also removes leftovers | yes |  |  |
| **DirectX Runtime** | Older DirectX 9-11 libraries that many games need | yes |  | yes |
| **Process Lasso** | Controls process priorities and CPU cores | yes |  | yes |
| **System Informer** | Advanced task manager | yes | yes | yes |
| **TaskSlinger** | Task Manager replacement |  | yes |  |
| **VC++ Redist** | Libraries that many games and programs need to run | yes |  | yes |
| **VC++ Redist x86** | The same libraries for 32-bit games and programs | yes |  | yes |

</details>

<details>
<summary><b>Network</b> (5)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **AmneziaVPN** | VPN client that can set up your own server | yes |  | yes |
| **Cloudflare WARP** | Free VPN that hides traffic from the provider | yes |  | yes |
| **Happ** | VPN client for subscriptions and vless, vmess and other keys | yes |  | yes |
| **INCY** | Xray proxy client for vless, vmess and other keys, early version | yes | yes |  |
| **zapret** | Unblocks Discord and YouTube without a VPN, run general.bat as administrator |  | yes |  |

</details>

<details>
<summary><b>AI</b> (5)</summary>
<br>

| Program | What it is | Install | Portable | Signature |
|:--|:--|:-:|:-:|:-:|
| **Antigravity** | Google's coding agents | yes |  | yes |
| **Antigravity IDE** | Google's code editor with AI agents | yes |  | yes |
| **ChatGPT** | ChatGPT app for Windows | yes |  | yes |
| **Claude** | Claude app for Windows | yes |  | yes |
| **OpenCode** | Open-source AI coding agent | yes |  | yes |

</details>

<details>
<summary><b>Browser extensions</b> (10)</summary>
<br>

| Extension | What it does |
|:--|:--|
| **Dark Reader** | Dark theme for any website |
| **Enhancer for YouTube** | YouTube player settings: volume, speed, cinema mode |
| **Ghostery** | Ad and tracker blocker |
| **Privacy Badger** | EFF's tracker blocker |
| **Proton Pass** | Proton's password manager |
| **Save image as Type** | Saves images as PNG, JPG or WebP from the context menu |
| **SponsorBlock** | Skips sponsored segments on YouTube |
| **Tampermonkey** | Runs user scripts on websites |
| **TWP - Translate Web Pages** | Translates whole pages |
| **Urban VPN Proxy** | Free VPN; researchers say it collects AI chat conversations |

</details>

## Security

- **Sources.** Files come from the developers' own websites, their GitHub and SourceForge pages, or mirrors the authors link to. The MSI Afterburner link comes from Microsoft's winget catalog.
- **Signatures.** If the publisher does not match, the installer will not run. Signatures inside portable archives are not checked.
- **HTTPS only.** Nothing is downloaded over an unencrypted connection.
- **Tamper protection.** Installers are kept in a folder only administrators can write to and are deleted afterwards.
- **Updates.** WinKit replaces itself only after you click `[ update ]` and only if the file matches the checksum GitHub shows for it.

Programs without a "yes" under Signature are either not signed by their authors or not verified yet. All programs belong to their respective developers. WinKit only downloads and runs them.

## Build

You need [Rust](https://rustup.rs) and [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the Windows SDK.

```powershell
git clone https://github.com/skeletongit/WinKit.git
cd WinKit
cargo build --release
```

The program will be at `target\release\winkit.exe`.

Rust embeds file paths in the binary. If you plan to share your build, run this first to keep your Windows user name out of it:

```powershell
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
```

<details>
<summary><b>Tests</b></summary>
<br>

```powershell
cargo test
cargo test -- --ignored --skip downloads_verify
cargo test downloads_verify -- --ignored --nocapture
```

The first command checks the logic. The second looks up every program online, opens its links and compares versions with winget; GitHub also runs it every week. The third downloads the whole catalog (about 7 GB), verifies signatures, unpacks the portable versions and cleans up after itself; set `WINKIT_ONLY` to a comma-separated list of names to check only those. None of them install anything.

</details>

<details>
<summary><b>Adding a program</b></summary>
<br>

Add a line to `APPS` and a description to `desc()` in [`src/catalog.rs`](src/catalog.rs):

```rust
gh("Notepad++", "tools", "notepad-plus-plus/notepad-plus-plus", "npp.*.installer.x64.exe", "npp.*.portable.x64.zip", NSIS).signed("NOTEPAD++"),
```

In order: name, category, repository, installer pattern, portable pattern, silent install switches. The name in `.signed()` must match the CN in the certificate exactly. If the publisher changes it, the new name appears in the `signature check failed` error.

</details>
