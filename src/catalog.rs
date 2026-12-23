use crate::core::{R, bare, glob, spicetify};
use std::path::Path;

pub enum Src {
    Gh(&'static str),
    Page(&'static str),
    Url,
    Tpu(&'static str),
    Yml(&'static str),
    Winget(&'static str),
    Ext(&'static str),
    Node,
    Firefox,
}

pub type Hook = fn(&Path) -> R<()>;

pub struct App {
    pub name: &'static str,
    pub cat: &'static str,
    pub src: Src,
    pub inst: &'static str,
    pub port: &'static str,
    pub args: &'static [&'static str],
    pub user: bool,
    pub hook: Option<Hook>,
    pub swap: (&'static str, &'static str),
    pub signer: &'static str,
}

const NSIS: &[&str] = &["/S"];
const INNO: &[&str] = &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-"];
const NONE: &[&str] = &[];

const fn app(name: &'static str, cat: &'static str, src: Src, inst: &'static str, port: &'static str, args: &'static [&'static str]) -> App {
    App { name, cat, src, inst, port, args, user: false, hook: None, swap: ("", ""), signer: "" }
}

const fn gh(name: &'static str, cat: &'static str, repo: &'static str, inst: &'static str, port: &'static str, args: &'static [&'static str]) -> App {
    app(name, cat, Src::Gh(repo), inst, port, args)
}

const fn page(name: &'static str, cat: &'static str, url: &'static str, inst: &'static str, port: &'static str, args: &'static [&'static str]) -> App {
    app(name, cat, Src::Page(url), inst, port, args)
}

const fn url(name: &'static str, cat: &'static str, inst: &'static str, port: &'static str, args: &'static [&'static str]) -> App {
    app(name, cat, Src::Url, inst, port, args)
}

impl App {
    const fn user(mut self) -> Self {
        self.user = true;
        self
    }

    const fn hook(mut self, h: Hook) -> Self {
        self.hook = Some(h);
        self
    }

    const fn signed(mut self, by: &'static str) -> Self {
        self.signer = by;
        self
    }

    const fn cpuid(mut self) -> Self {
        self.swap = ("https://www.cpuid.com/downloads/", "https://download.cpuid.com/");
        self
    }
}

pub const APPS: &[App] = &[
    url("Google Chrome", "browser", "https://dl.google.com/dl/chrome/install/googlechromestandaloneenterprise64.msi", "", NONE).signed("Google LLC"),
    app("Firefox", "browser", Src::Firefox, "*.exe", "", NSIS).signed("Mozilla Corporation"),
    gh("Brave", "browser", "brave/brave-browser", "BraveBrowserStandaloneSilentSetup.exe", "brave-v*-win32-x64.zip", NONE).signed("Brave Software, Inc."),
    gh("Helium", "browser", "imputnet/helium-windows", "helium_*_x64-installer.exe", "helium_*_x64-windows.zip", NSIS).signed("imput LLC"),
    gh("Zen Browser", "browser", "zen-browser/desktop", "zen.installer.exe", "", NSIS).signed("Open Source Developer Oscar Gonzalez Moreno"),
    page("LibreWolf", "browser", "https://librewolf.net/installation/windows/", "librewolf-*-windows-x86_64-setup.exe", "librewolf-*-windows-x86_64-portable.zip", NSIS),
    page("Vivaldi", "browser", "https://vivaldi.com/download/", "vivaldi.*.x64.exe", "", &["--vivaldi-silent", "--do-not-launch-chrome", "--system-level"]).signed("Vivaldi Technologies AS"),
    page("Tor Browser", "browser", "https://aus1.torproject.org/torbrowser/update_3/release/download-windows-x86_64.json", "tor-browser-windows-x86_64-portable-*.exe", "", NSIS).user().signed("THE TOR PROJECT, INC."),
    gh("Telegram", "chat", "telegramdesktop/tdesktop", "td-setup-win-x64-*.exe", "td-portable-win-x64-*.zip", INNO).signed("Telegram FZ-LLC"),
    gh("freshGram", "chat", "Snowy-Fluffy/freshGram", "", "freshgram-windows-portable.zip", NONE),
    url("Discord", "chat", "https://discord.com/api/downloads/distributions/app/installers/latest?channel=stable&platform=win&arch=x64", "", &["-s"]).signed("Discord Inc."),
    gh("└ Vencord", "chat", "Vencord/Installer", "vencordinstallercli.exe", "", &["-install", "-branch", "stable"]),
    gh("LocalSend", "chat", "localsend/localsend", "localsend-*-windows-x86-64.exe !cli", "localsend-*-windows-x86-64.zip", INNO).signed("Tien Do Nam"),
    url("AnyDesk", "chat", "", "https://download.anydesk.com/AnyDesk.exe", NONE).signed("AnyDesk Software GmbH"),
    gh("RustDesk", "chat", "rustdesk/rustdesk", "rustdesk-*-x86_64.msi", "rustdesk-*-x86_64.exe", NONE).signed("Purslane"),
    page("TeamSpeak", "chat", "https://teamspeak.com/en/downloads/", "*/client/*/teamspeak-client.msi", "", NONE).signed("TeamSpeak Systems GmbH"),
    url("Spotify", "media", "https://download.scdn.co/SpotifySetup.exe", "", &["/silent"]).user().signed("Spotify AB"),
    gh("└ Spicetify", "media", "spicetify/cli", "spicetify-*-windows-x64.zip", "", NONE).hook(spicetify),
    gh("SoundCloud RPC", "media", "richardhbtz/soundcloud-rpc", "soundcloud-*-installer-win.exe", "", NSIS),
    gh("grab.", "media", "citruzss-sketch/grab-releases", "grab-windows-setup.exe", "", NSIS).user(),
    page("VLC", "media", "https://download.videolan.org/pub/videolan/vlc/last/win64/", "vlc-*-win64.exe", "vlc-*-win64.zip", NSIS).signed("VideoLAN"),
    page("foobar2000", "media", "https://www.foobar2000.org/download", "foobar2000-x64_v*.exe !preview", "", NSIS).signed("Illustrate Ltd"),
    page("Equalizer APO", "media", "https://sourceforge.net/projects/equalizerapo/rss?path=/", "*/equalizerapo-x64-*.exe/download", "", NSIS),
    page("└ Peace", "media", "https://sourceforge.net/projects/peace-equalizer-apo-extension/rss?path=/", "*/files/peacesetup.exe/download", "", NONE).signed("Petrus Eduard Verbeek"),
    gh("OBS Studio", "media", "obsproject/obs-studio", "obs-studio-*-windows-x64-installer.exe", "obs-studio-*-windows-x64.zip", NSIS).signed("OBS Project, LLC"),
    gh("ShareX", "media", "ShareX/ShareX", "sharex-*-setup-x64.exe", "sharex-*-portable-x64.zip", INNO),
    page("Shutter Encoder", "media", "https://www.shutterencoder.com/", "*/sdc_download/468/*", "*/sdc_download/493/*", INNO).signed("Paul Pacifico"),
    gh("LosslessCut", "media", "mifi/lossless-cut", "", "losslesscut-win-x64.7z", NONE),
    gh("HandBrake", "media", "HandBrake/HandBrake", "handbrake-*-x86_64-win_gui.exe", "handbrake-*-x86_64-win_gui.zip", NSIS).signed("Open Source Developer Scott Rae"),
    gh("ImageGlass", "media", "d2phap/ImageGlass", "imageglass_*_win-x64.msi", "imageglass_*_win-x64.zip", NONE).signed("Duong Dieu Phap"),
    gh("qBittorrent", "media", "qbittorrent/qBittorrent", "qbittorrent_*_x64_setup.exe !lt12", "", NSIS),
    gh("Audacity", "media", "audacity/audacity", "audacity-win-*-x86_64.msi", "", NONE).signed("MUSECY SM LTD"),
    page("GIMP", "media", "https://www.gimp.org/downloads/", "gimp-*-setup.exe", "", &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/ALLUSERS"]).signed("Jernej Simončič"),
    page("Krita", "media", "https://krita.org/en/download/", "krita-x64-*-setup.exe", "", NSIS).signed("K Desktop Environment e.V."),
    gh("7-Zip", "tools", "ip7z/7zip", "7z*-x64.exe", "", NSIS),
    page("Everything", "tools", "https://www.voidtools.com/downloads/", "everything-*.x64-setup.exe !a.x64 !b.x64", "everything-*.x64.zip !a.x64 !b.x64", NSIS).signed("voidtools PTY LTD"),
    gh("Notepad++", "tools", "notepad-plus-plus/notepad-plus-plus", "npp.*.installer.x64.exe", "npp.*.portable.x64.zip", NSIS).signed("NOTEPAD++"),
    gh("Filee", "tools", "KnifeLemon/Filee", "filee-*-win-setup.exe", "filee-*-win-portable.zip", NONE).signed("Open Source Developer MYEONGGU KIM"),
    gh("AutoHotkey", "tools", "AutoHotkey/AutoHotkey", "autohotkey_*_setup.exe", "autohotkey_*.zip", &["/silent"]),
    page("WizTree", "tools", "https://diskanalyzer.com/download", "wiztree_*_setup.exe", "wiztree_*_portable.zip", INNO).signed("Antibody Software Limited"),
    gh("Rufus", "tools", "pbatard/rufus", "", "rufus-*p.exe", NONE).signed("Akeo Consulting"),
    gh("Ventoy", "tools", "ventoy/Ventoy", "", "ventoy-*-windows.zip", NONE),
    gh("PowerToys", "tools", "microsoft/PowerToys", "powertoyssetup-*-x64.exe", "", &["/quiet", "/norestart"]).signed("Microsoft Corporation"),
    url("Bitwarden", "tools", "https://bitwarden.com/download/?app=desktop&platform=windows", "https://bitwarden.com/download/?app=desktop&platform=windows&variant=portable", &["/S", "/currentuser"]).user().signed("Bitwarden Inc."),
    gh("Obsidian", "tools", "obsidianmd/obsidian-releases", "obsidian-*.exe", "", &["/S", "/currentuser"]).user(),
    page("SumatraPDF", "tools", "https://www.sumatrapdfreader.org/download-free-pdf-viewer", "sumatrapdf-*-64-install.exe", "sumatrapdf-*-64.zip", &["-install", "-all-users", "-s"]).signed("Krzysztof Kowalczyk"),
    gh("Git", "dev", "git-for-windows/git", "git-*-64-bit.exe", "mingit-*-64-bit.zip", INNO).signed("Johannes Schindelin"),
    gh("GitHub CLI", "dev", "cli/cli", "gh_*_windows_amd64.msi", "gh_*_windows_amd64.zip", NONE).signed("GitHub, Inc."),
    gh("Windows Terminal", "dev", "microsoft/terminal", "", "microsoft.windowsterminal_*_x64.zip", NONE),
    page("NVIDIA App", "hw", "https://www.nvidia.com/en-us/software/nvidia-app/", "nvidia_app_v*_x64.exe", "", &["-s", "-noreboot", "-noeula", "-nofinish", "-nosplash"]).signed("NVIDIA Corporation"),
    page("AMD Adrenalin", "hw", "https://www.amd.com/en/support/download/drivers.html", "amd-software-adrenalin-edition-*-minimalsetup-*_web.exe", "", NONE).signed("Advanced Micro Devices"),
    app("NVCleanstall", "hw", Src::Tpu("techpowerup-nvcleanstall"), "", "*", NONE).signed("TechPowerUp LLC"),
    app("DDU", "hw", Src::Tpu("display-driver-uninstaller-ddu"), "*", "", NSIS).signed("Wagnardsoft"),
    app("MSI Afterburner", "hw", Src::Winget("Guru3D.Afterburner"), "*.zip", "", NSIS).signed("MICRO-STAR INTERNATIONAL CO., LTD."),
    page("CPU-Z", "hw", "https://www.cpuid.com/softwares/cpu-z.html", "cpu-z_*-en.exe", "cpu-z_*-en.zip", INNO).cpuid().signed("CPUID"),
    page("HWMonitor", "hw", "https://www.cpuid.com/softwares/hwmonitor.html", "hwmonitor_*.exe", "hwmonitor_*.zip", INNO).cpuid().signed("CPUID"),
    url("LatencyMon", "hw", "https://www.resplendence.com/download/LatencyMon.exe", "", INNO).signed("SOFTREV LABS S.R.L.S."),
    page("NGENUITY", "hw", "https://hyperx.com/pages/ngenuity", "*/ngenuity/stable/*/hyperx_ngenuity_installer.exe", "", &["--silent"]).signed("HP Inc."),
    page("NGENUITY Legacy", "hw", "https://hyperx.com/pages/ngenuity", "*/ngenuity_installer/hyperx_ngenuity_installer_*.exe", "", NONE).signed("HP Inc."),
    gh("Battery Monitor", "hw", "ferloom/Wireless-Device-Battery-Monitor", "batteryhub-taskbar-setup-*.exe", "", NSIS),
    url("Steam", "games", "https://cdn.akamai.steamstatic.com/client/installer/SteamSetup.exe", "", NSIS).signed("Valve Corp."),
    url("Epic Games", "games", "https://launcher-public-service-prod06.ol.epicgames.com/launcher/api/installer/download/EpicGamesLauncherSetup-x86_64.exe", "", &["--silent", "--skip-autolaunch"]).user().signed("Epic Games Inc."),
    gh("Prism Launcher", "games", "PrismLauncher/PrismLauncher", "prismlauncher-windows-msvc-setup-*.exe", "prismlauncher-windows-msvc-portable-*.zip", NSIS),
    gh("Modrinth App", "games", "modrinth/code", "modrinth.app_*_x64-setup.exe", "", NSIS).signed("Rinth, Inc."),
    gh("16Launcher", "games", "launcherdev11/rust-launcher", "16launcher_*_x64-setup.exe", "", NSIS),
    app("Lunar Client", "games", Src::Yml("https://launcherupdates.lunarclientcdn.com/latest-ow.yml"), "*.exe", "", NSIS).signed("Moonsworth, LLC"),
    url("Roblox", "games", "https://www.roblox.com/download/client?os=win", "", &["-install", "-silent"]).user().signed("Roblox Corporation"),
    url("VC++ Redist", "system", "https://aka.ms/vc14/vc_redist.x64.exe", "", &["/install", "/quiet", "/norestart"]).signed("Microsoft Corporation"),
    url("VC++ Redist x86", "system", "https://aka.ms/vc14/vc_redist.x86.exe", "", &["/install", "/quiet", "/norestart"]).signed("Microsoft Corporation"),
    gh("System Informer", "system", "winsiderss/systeminformer", "systeminformer-*-release-setup.exe", "systeminformer-*-bin.zip", &["-silent"]).signed("Winsider Seminars & Solutions Inc."),
    url("Process Lasso", "system", "https://dl.bitsum.com/files/processlassosetup64.exe", "", NSIS).signed("Bitsum Technologies (Bitsum LLC)"),
    gh("BCUninstaller", "system", "BCUninstaller/Bulk-Crap-Uninstaller", "bcuninstaller_*_setup.exe", "", INNO),
    url("Autoruns", "system", "", "https://download.sysinternals.com/files/Autoruns.zip", NONE),
    page("TaskSlinger", "system", "https://taskslinger.net/", "", "x64", NONE),
    url("DirectX Runtime", "system", "https://download.microsoft.com/download/1/7/1/1718CCC4-6315-4D8E-9543-8E28A4E18C4C/dxwebsetup.exe", "", &["/Q"]).signed("Microsoft Corporation"),
    url(".NET Desktop 8", "system", "https://aka.ms/dotnet/8.0/windowsdesktop-runtime-win-x64.exe", "", &["/install", "/quiet", "/norestart"]).signed(".NET"),
    url(".NET Desktop 10", "system", "https://aka.ms/dotnet/10.0/windowsdesktop-runtime-win-x64.exe", "", &["/install", "/quiet", "/norestart"]).signed(".NET"),
    page("CrystalDiskInfo", "hw", "https://sourceforge.net/projects/crystaldiskinfo/rss?path=/", "*/crystaldiskinfo*.exe/download !shizuku !aoi !kureikei !ads", "*/crystaldiskinfo*.zip/download !shizuku !aoi !kureikei !src", INNO).signed("CrystalMark Inc."),
    gh("TranslucentTB", "tools", "TranslucentTB/TranslucentTB", "bundle.msixbundle", "translucenttb-portable-x64.zip", NONE).signed("04797BBC-C7BB-462F-9B66-331C81E27C0E"),
    gh("zapret", "net", "Flowseal/zapret-discord-youtube", "", "zapret-discord-youtube-*.zip", NONE),
    gh("Happ", "net", "Happ-proxy/happ-desktop", "setup-happ.x64.exe", "", INNO).signed("Flyfrog LLC"),
    gh("AmneziaVPN", "net", "amnezia-vpn/amnezia-client", "amneziavpn_*_windows_x64.exe", "", &["install", "--confirm-command", "--accept-messages"]).signed("Privacy Technologies OÜ"),
    url("Cloudflare WARP", "net", "https://downloads.cloudflareclient.com/v1/download/windows/ga", "", NONE).signed("Cloudflare, Inc."),
    gh("INCY", "net", "INCY-DEV/incy-platforms", "incy-windows-setup.exe", "incy-windows-portable.zip", INNO).user(),
    page("CRU", "hw", "https://www.monitortests.com/forum/Thread-Custom-Resolution-Utility-CRU", "", "*/download/cru/cru-*.zip !src", NONE),
    gh("Profile Inspector", "hw", "Orbmu2k/nvidiaProfileInspector", "", "nvidiaprofileinspector.zip", NONE),
    page("Soundkeeper", "media", "https://veg.by/ru/projects/soundkeeper/", "", "soundkeeper.7z", NONE),
    app("GPU-Z", "hw", Src::Tpu("techpowerup-gpu-z"), "", "*", NONE).signed("TechPowerUp LLC"),
    page("HWiNFO", "hw", "https://www.sac.sk/files.php?d=13&l=H", "*/utildiag/hwi_*x.exe", "*/utildiag/hwi_*.zip", INNO).signed("REALiX, s.r.o."),
    page("Python", "dev", "https://www.python.org/downloads/windows/", "python-*-amd64.exe !0a !0b !0rc", "", &["/quiet", "InstallAllUsers=1", "PrependPath=1"]).signed("Python Software Foundation"),
    app("Node.js", "dev", Src::Node, "*.msi", "*.zip", NONE).signed("OpenJS Foundation"),
    gh("Java 21", "dev", "adoptium/temurin21-binaries", "openjdk21u-jdk_x64_windows_hotspot_*.msi", "openjdk21u-jdk_x64_windows_hotspot_*.zip", NONE).signed("Eclipse Foundation"),
    url("GitHub Desktop", "dev", "https://central.github.com/deployments/desktop/desktop/latest/win32", "", &["--silent"]).user().signed("GitHub, Inc."),
    url("Rust", "dev", "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe", "", &["-y"]).user(),
    url("VS Code", "dev", "https://code.visualstudio.com/sha/download?build=stable&os=win32-x64", "https://code.visualstudio.com/sha/download?build=stable&os=win32-x64-archive", &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/MERGETASKS=!runcode"]).signed("Microsoft Corporation"),
    app("Claude", "ai", Src::Winget("Anthropic.Claude"), "*/x64/*.exe", "", &["--silent"]).user().signed("Anthropic, PBC"),
    page("Antigravity", "ai", "https://antigravity.google/download", "*/windows-x64/antigravity-x64.exe", "", NSIS).user().signed("Google LLC"),
    page("Antigravity IDE", "ai", "https://antigravity.google/download", "*/windows-x64/antigravity%20ide.exe", "", &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/MERGETASKS=!runcode"]).user().signed("Google LLC"),
    gh("OpenCode", "ai", "anomalyco/opencode", "opencode-desktop-win-x64.exe", "", NSIS).user().signed("Anomaly Innovations, Inc https://anoma.ly/"),
    app("ChatGPT", "ai", Src::Winget("OpenAI.ChatGPT"), "*-x64.msix", "", NONE).signed("50BDFD77-8903-4850-9FFE-6E8522F64D5B"),
    url("CurseForge", "games", "https://curseforge.overwolf.com/downloads/curseforge-latest-win64.exe", "", NSIS).user().signed("Overwolf Ltd"),
    gh("OpenAugustus+", "games", "hexwhited/OpenAugustus-Plus", "", "openaugustus+-loader.bat", NONE),
    ext("Dark Reader", "eimadpbcbfnmbkopoojfekhnkhdbieeh"),
    ext("Enhancer for YouTube", "ponfpcnoihfmfllpaingbgckeeldkhle"),
    ext("Privacy Badger", "pkehgijcmpdhfbdbbnkijodmdjhbjlgp"),
    ext("Proton Pass", "ghmbeldphafepmbegfdlkpapadhbakde"),
    ext("Save image as Type", "agddafeppiiohhalnjfhcfjemjjcgmcb"),
    ext("SponsorBlock", "mnjggcdmjocbbbhaepdhchncahnbgone"),
    ext("Tampermonkey", "dhdgffkkebhmkfjojejmpbldmpobfkfo"),
    ext("TWP - Translate Web Pages", "gkkkcomfmldkigajkmljnbpiajbpbgdg"),
    ext("Ghostery", "mlomiejdfkolichcflejclcbmpeaniij"),
    ext("Urban VPN Proxy", "eppiocemhmnlbhjplcgkofciiegomcon"),
];

const fn ext(name: &'static str, id: &'static str) -> App {
    app(name, "ext", Src::Ext(id), "store", "", NONE)
}

impl App {
    /// Folder inside the portable dir.
    pub fn folder(&self) -> &'static str {
        self.name.trim_start_matches("└ ")
    }

    /// Whether `entry` from the Windows list of installed programs is this app.
    pub fn is(&self, entry: &str) -> bool {
        // the old client, it lives next to version 6
        if entry.starts_with("TeamSpeak 3") {
            return false;
        }
        let names: &[&str] = match self.name {
            "Firefox" => &["Mozilla Firefox"],
            "Telegram" => &["Telegram Desktop"],
            "SoundCloud RPC" => &["SoundCloud"],
            "VLC" => &["VLC media player"],
            "Windows Terminal" => &["Microsoft.WindowsTerminal_*"],
            "AMD Adrenalin" => &["AMD Software"],
            "DDU" => &["Display Driver Uninstaller"],
            "CPU-Z" => &["CPUID CPU-Z"],
            "HWMonitor" => &["CPUID HWMonitor"],
            "NGENUITY" => &["HyperX NGENUITY"],
            "Battery Monitor" => &["BatteryHub Taskbar"],
            "Epic Games" => &["Epic Games Launcher"],
            "Lunar Client" => &["Lunar Client", "Uninstall Lunar Client"],
            "VC++ Redist" => &["Microsoft Visual C++ v14 Redistributable (x64)*", "Microsoft Visual C++ 2015-2022 Redistributable (x64)*"],
            "VC++ Redist x86" => &["Microsoft Visual C++ v14 Redistributable (x86)*", "Microsoft Visual C++ 2015-2022 Redistributable (x86)*"],
            "Roblox" => &["Roblox Player*"],
            "Cloudflare WARP" => &["Cloudflare One Client", "Cloudflare WARP"],
            ".NET Desktop 8" => &["Microsoft Windows Desktop Runtime - 8.*(x64)*"],
            ".NET Desktop 10" => &["Microsoft Windows Desktop Runtime - 10.*(x64)*"],
            "TranslucentTB" => &["28017CharlesMilette.TranslucentTB_*"],
            "Happ" => &["Happ - Proxy Utility"],
            "HWiNFO" => &["HWiNFO*"],
            "Python" => &["Python 3.*(64-bit)"],
            "Java 21" => &["Eclipse Temurin JDK with Hotspot 21.*(x64)"],
            "Rust" => &["Rustup*"],
            "VS Code" => &["Microsoft Visual Studio Code"],
            "ChatGPT" => &["OpenAI.Codex_*"],
            "Claude" => &["Claude", "Claude_*"],
            _ => &[self.name],
        };
        names.iter().any(|n| if n.contains('*') { glob(n, entry) } else { bare(entry).eq_ignore_ascii_case(n) })
    }

    /// Page to open in the browser when the site refuses to give the file to a program.
    pub fn manual(&self) -> Option<&'static str> {
        match self.src {
            Src::Page(url) if self.name == "TeamSpeak" => Some(url),
            _ => None,
        }
    }

    /// Page that names the version, and the text right before it, for apps whose file does not tell it.
    pub fn ver_page(&self) -> Option<(&'static str, &'static str)> {
        Some(match self.name {
            // only a version that most users already get: that is the one in the installer
            "Google Chrome" => ("https://versionhistory.googleapis.com/v1/chrome/platforms/win64/channels/stable/versions/all/releases?filter=endtime=none,fraction%3E=0.5", "\"version\": \""),
            "Roblox" => ("https://clientsettingscdn.roblox.com/v2/client-version/WindowsPlayer", "\"version\":\""),
            "Rust" => ("https://static.rust-lang.org/rustup/release-stable.toml", "\nversion = '"),
            "Autoruns" => ("https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns", "Autoruns v"),
            _ => return None,
        })
    }

    pub fn gecko(&self) -> Option<(&'static str, &'static str)> {
        Some(match self.name {
            "Dark Reader" => ("darkreader", "addon@darkreader.org"),
            "Enhancer for YouTube" => ("enhancer-for-youtube", "enhancerforyoutube@maximerf.addons.mozilla.org"),
            "Privacy Badger" => ("privacy-badger17", "jid1-MnnxcxisBPnSXQ@jetpack"),
            "Proton Pass" => ("proton-pass", "78272b6fa58f4a1abaac99321d503a20@proton.me"),
            "Save image as Type" => ("siat", "SaveImageAsType@d7om.dev"),
            "SponsorBlock" => ("sponsorblock","sponsorBlocker@ajay.app"),
            "Tampermonkey" => ("tampermonkey", "firefox@tampermonkey.net"),
            "TWP - Translate Web Pages" => ("traduzir-paginas-web", "{036a55b4-5e72-4d05-a06c-cba2dfcc134a}"),
            "Ghostery" => ("ublock-origin", "uBlock0@raymondhill.net"),
            _ => return None,
        })
    }

    pub fn desc(&self) -> &'static str {
        match self.name {
            "Google Chrome" => "Google's web browser",
            "Firefox" => "Mozilla's web browser",
            "Brave" => "Chromium browser with a built-in ad blocker",
            "Helium" => "lightweight private Chromium browser with uBlock built in",
            "Telegram" => "messenger",
            "freshGram" => "Telegram fork with customization and plugins",
            "Discord" => "voice and text chat",
            "└ Vencord" => "Discord mod with plugins and themes",
            "LocalSend" => "sends files between devices over the local network",
            "AnyDesk" => "remote desktop access",
            "RustDesk" => "open-source remote desktop access",
            "Spotify" => "music streaming",
            "└ Spicetify" => "themes and extensions for Spotify, installs the marketplace",
            "SoundCloud RPC" => "SoundCloud client with Discord status and no ads",
            "VLC" => "video player that opens almost any format",
            "foobar2000" => "lightweight audio player",
            "Equalizer APO" => "system-wide audio equalizer",
            "OBS Studio" => "screen recording and live streaming",
            "ShareX" => "screenshots and screen recording",
            "Shutter Encoder" => "video and audio converter",
            "LosslessCut" => "fast video trimming without re-encoding",
            "ImageGlass" => "image viewer",
            "qBittorrent" => "ad-free torrent client",
            "7-Zip" => "file archiver",
            "Everything" => "instant file search across all drives",
            "Notepad++" => "text editor",
            "Filee" => "offline converter for images, documents, video and audio",
            "AutoHotkey" => "hotkey and automation scripts",
            "WizTree" => "shows what takes up disk space",
            "Rufus" => "creates bootable USB drives",
            "Ventoy" => "multiboot USB drive: copy ISO files and boot",
            "Git" => "version control system",
            "Windows Terminal" => "Microsoft's terminal with tabs",
            "NVIDIA App" => "drivers and settings for NVIDIA graphics cards",
            "AMD Adrenalin" => "drivers and settings for AMD graphics cards",
            "NVCleanstall" => "installs the NVIDIA driver without extra components",
            "DDU" => "completely removes graphics drivers",
            "MSI Afterburner" => "GPU overclocking and in-game monitoring",
            "CPU-Z" => "CPU, memory and motherboard details",
            "HWMonitor" => "temperatures, voltages and fan speeds",
            "LatencyMon" => "finds drivers that cause audio crackling and system lag",
            "NGENUITY" => "settings for HyperX devices",
            "NGENUITY Legacy" => "older NGENUITY for older HyperX devices",
            "Battery Monitor" => "wireless device battery level in the tray",
            "Steam" => "game store and launcher",
            "Epic Games" => "Epic's game store and launcher",
            "Prism Launcher" => "Minecraft launcher with multiple instances",
            "Modrinth App" => "Minecraft launcher with mods from Modrinth",
            "16Launcher" => "Minecraft launcher with a mod manager",
            "Lunar Client" => "Minecraft PvP client with an FPS boost",
            "VC++ Redist" => "libraries that many games and programs need to run",
            "VC++ Redist x86" => "the same libraries for 32-bit games and programs",
            "Zen Browser" => "Firefox-based browser with vertical tabs and workspaces",
            "LibreWolf" => "Firefox with privacy settings on and telemetry off",
            "Vivaldi" => "Chromium browser with lots of settings",
            "Tor Browser" => "anonymous browser over the Tor network, installs to the desktop",
            "TeamSpeak" => "voice chat on your own or public servers, version 6 beta",
            "Audacity" => "audio editor and recorder",
            "GIMP" => "image editor",
            "Krita" => "drawing and painting",
            "SumatraPDF" => "fast PDF and e-book reader",
            "GitHub CLI" => "GitHub from the command line",
            "Roblox" => "game platform",
            "Cloudflare WARP" => "free VPN that hides traffic from the provider",
            "System Informer" => "advanced task manager",
            "Process Lasso" => "controls process priorities and CPU cores",
            "BCUninstaller" => "bulk uninstaller that also removes leftovers",
            "Autoruns" => "everything that starts with Windows",
            "TaskSlinger" => "Task Manager replacement",
            "DirectX Runtime" => "older DirectX 9-11 libraries that many games need",
            ".NET Desktop 8" => ".NET 8 runtime for programs that require it",
            ".NET Desktop 10" => ".NET 10 runtime for programs that require it",
            "CrystalDiskInfo" => "SSD and HDD health and temperature",
            "TranslucentTB" => "transparent taskbar",
            "zapret" => "unblocks Discord and YouTube without a VPN, run general.bat as administrator",
            "└ Peace" => "friendly interface for Equalizer APO, its installer asks for settings",
            "CRU" => "monitor overclocking and custom resolutions",
            "Profile Inspector" => "hidden NVIDIA driver settings for each game",
            "Soundkeeper" => "keeps the sound card awake: no clicks or cut-off starts",
            "GPU-Z" => "everything about the graphics card: chip, memory, clocks, sensors",
            "HWiNFO" => "the most detailed hardware information and monitoring",
            "Python" => "programming language, added to PATH",
            "Node.js" => "JavaScript outside the browser, latest LTS release",
            "GitHub Desktop" => "Git with a proper interface",
            "Rust" => "Rust language, installed with rustup",
            "VS Code" => "Microsoft's code editor",
            "Claude" => "Claude app for Windows",
            "Antigravity" => "Google's coding agents",
            "Antigravity IDE" => "Google's code editor with AI agents",
            "ChatGPT" => "ChatGPT app for Windows",
            "CurseForge" => "mods and modpacks for Minecraft and other games, without Overwolf",
            "OpenAugustus+" => "Minecraft 1.8.9 client, started with a .bat loader",
            "OpenCode" => "open-source AI coding agent",
            "Happ" => "VPN client for subscriptions and vless, vmess and other keys",
            "grab." => "music player from Telegram with search and shared listening",
            "HandBrake" => "video converter and compressor, needs .NET Desktop 10",
            "PowerToys" => "Microsoft's set of Windows utilities",
            "Bitwarden" => "password manager",
            "Obsidian" => "notes stored as Markdown files",
            "Java 21" => "Java for Minecraft mods, servers and other programs, Eclipse Temurin JDK",
            "AmneziaVPN" => "VPN client that can set up your own server",
            "INCY" => "Xray proxy client for vless, vmess and other keys, early version",
            "Dark Reader" => "dark theme for any website",
            "Enhancer for YouTube" => "YouTube player settings: volume, speed, cinema mode",
            "Privacy Badger" => "EFF's tracker blocker",
            "Proton Pass" => "Proton's password manager",
            "Save image as Type" => "saves images as PNG, JPG or WebP from the context menu",
            "SponsorBlock" => "skips sponsored segments on YouTube",
            "Tampermonkey" => "runs user scripts on websites",
            "TWP - Translate Web Pages" => "translates whole pages",
            "Ghostery" => "ad and tracker blocker",
            "Urban VPN Proxy" => "free VPN; researchers say it collects AI chat conversations",
            _ => "",
        }
    }
}
