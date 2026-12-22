use crate::core::{R, spicetify};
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
    gh("Telegram", "chat", "telegramdesktop/tdesktop", "td-setup-win-x64-*.exe", "td-portable-win-x64-*.zip", INNO).signed("Telegram FZ-LLC"),
    gh("freshGram", "chat", "Snowy-Fluffy/freshGram", "", "freshgram-windows-portable.zip", NONE),
    url("Discord", "chat", "https://discord.com/api/downloads/distributions/app/installers/latest?channel=stable&platform=win&arch=x64", "", &["-s"]).signed("Discord Inc."),
    gh("└ Vencord", "chat", "Vencord/Installer", "vencordinstallercli.exe", "", &["-install", "-branch", "stable"]),
    gh("LocalSend", "chat", "localsend/localsend", "localsend-*-windows-x86-64.exe !cli", "localsend-*-windows-x86-64.zip", INNO).signed("Tien Do Nam"),
    url("AnyDesk", "chat", "", "https://download.anydesk.com/AnyDesk.exe", NONE).signed("AnyDesk Software GmbH"),
    gh("RustDesk", "chat", "rustdesk/rustdesk", "rustdesk-*-x86_64.msi", "rustdesk-*-x86_64.exe", NONE).signed("Purslane"),
    url("Spotify", "media", "https://download.scdn.co/SpotifySetup.exe", "", &["/silent"]).user().signed("Spotify AB"),
    gh("└ Spicetify", "media", "spicetify/cli", "spicetify-*-windows-x64.zip", "", NONE).hook(spicetify),
    gh("SoundCloud RPC", "media", "richardhbtz/soundcloud-rpc", "soundcloud-*-installer-win.exe", "", NSIS),
    page("VLC", "media", "https://download.videolan.org/pub/videolan/vlc/last/win64/", "vlc-*-win64.exe", "vlc-*-win64.zip", NSIS).signed("VideoLAN"),
    page("foobar2000", "media", "https://www.foobar2000.org/download", "foobar2000-x64_v*.exe !preview", "", NSIS).signed("Illustrate Ltd"),
    page("Equalizer APO", "media", "https://sourceforge.net/projects/equalizerapo/rss?path=/", "*/equalizerapo-x64-*.exe/download", "", NSIS),
    page("└ Peace", "media", "https://sourceforge.net/projects/peace-equalizer-apo-extension/rss?path=/", "*/files/peacesetup.exe/download", "", NONE).signed("Petrus Eduard Verbeek"),
    gh("OBS Studio", "media", "obsproject/obs-studio", "obs-studio-*-windows-x64-installer.exe", "obs-studio-*-windows-x64.zip", NSIS).signed("OBS Project, LLC"),
    gh("ShareX", "media", "ShareX/ShareX", "sharex-*-setup-x64.exe", "sharex-*-portable-x64.zip", INNO),
    page("Shutter Encoder", "media", "https://www.shutterencoder.com/", "*/sdc_download/468/*", "*/sdc_download/493/*", INNO),
    gh("LosslessCut", "media", "mifi/lossless-cut", "", "losslesscut-win-x64.7z", NONE),
    gh("ImageGlass", "media", "d2phap/ImageGlass", "imageglass_*_win-x64.msi", "imageglass_*_win-x64.zip", NONE).signed("Duong Dieu Phap"),
    gh("qBittorrent", "media", "qbittorrent/qBittorrent", "qbittorrent_*_x64_setup.exe !lt12", "", NSIS),
    gh("7-Zip", "tools", "ip7z/7zip", "7z*-x64.exe", "", NSIS),
    page("Everything", "tools", "https://www.voidtools.com/downloads/", "everything-*.x64-setup.exe !a.x64 !b.x64", "everything-*.x64.zip !a.x64 !b.x64", NSIS).signed("voidtools PTY LTD"),
    gh("Notepad++", "tools", "notepad-plus-plus/notepad-plus-plus", "npp.*.installer.x64.exe", "npp.*.portable.x64.zip", NSIS).signed("NOTEPAD++"),
    gh("Filee", "tools", "KnifeLemon/Filee", "filee-*-win-setup.exe", "filee-*-win-portable.zip", NONE).signed("Open Source Developer MYEONGGU KIM"),
    gh("AutoHotkey", "tools", "AutoHotkey/AutoHotkey", "autohotkey_*_setup.exe", "autohotkey_*.zip", &["/silent"]),
    page("WizTree", "tools", "https://diskanalyzer.com/download", "wiztree_*_setup.exe", "wiztree_*_portable.zip", INNO).signed("Antibody Software Limited"),
    gh("Rufus", "tools", "pbatard/rufus", "", "rufus-*p.exe", NONE).signed("Akeo Consulting"),
    gh("Ventoy", "tools", "ventoy/Ventoy", "", "ventoy-*-windows.zip", NONE),
    gh("Git", "dev", "git-for-windows/git", "git-*-64-bit.exe", "mingit-*-64-bit.zip", INNO).signed("Johannes Schindelin"),
    gh("Windows Terminal", "dev", "microsoft/terminal", "", "microsoft.windowsterminal_*_x64.zip", NONE),
    page("NVIDIA App", "hw", "https://www.nvidia.com/en-us/software/nvidia-app/", "nvidia_app_v*_x64.exe", "", &["-s", "-noreboot", "-noeula", "-nofinish", "-nosplash"]).signed("NVIDIA Corporation"),
    page("AMD Adrenalin", "hw", "https://www.amd.com/en/support/download/drivers.html", "amd-software-adrenalin-edition-*-minimalsetup-*_web.exe", "", NONE),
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
    url("Epic Games", "games", "https://launcher-public-service-prod06.ol.epicgames.com/launcher/api/installer/download/EpicGamesLauncherInstaller.msi", "", NONE).signed("Epic Games Inc."),
    gh("Prism Launcher", "games", "PrismLauncher/PrismLauncher", "prismlauncher-windows-msvc-setup-*.exe", "prismlauncher-windows-msvc-portable-*.zip", NSIS),
    gh("Modrinth App", "games", "modrinth/code", "modrinth.app_*_x64-setup.exe", "", NSIS).signed("Rinth, Inc."),
    gh("16Launcher", "games", "launcherdev11/rust-launcher", "16launcher_*_x64-setup.exe", "", NSIS),
    app("Lunar Client", "games", Src::Yml("https://launcherupdates.lunarclientcdn.com/"), "*.exe", "", NSIS).signed("Moonsworth, LLC"),
    url("VC++ Redist", "system", "https://aka.ms/vs/17/release/vc_redist.x64.exe", "", &["/install", "/quiet", "/norestart"]).signed("Microsoft Corporation"),
    gh("System Informer", "system", "winsiderss/systeminformer", "systeminformer-*-release-setup.exe", "systeminformer-*-bin.zip", &["-silent"]).signed("Winsider Seminars & Solutions Inc."),
    url("Process Lasso", "system", "https://dl.bitsum.com/files/processlassosetup64.exe", "", NSIS).signed("Bitsum Technologies (Bitsum LLC)"),
    gh("BCUninstaller", "system", "BCUninstaller/Bulk-Crap-Uninstaller", "bcuninstaller_*_setup.exe", "", INNO),
    url("Autoruns", "system", "", "https://download.sysinternals.com/files/Autoruns.zip", NONE),
    page("TaskSlinger", "system", "https://taskslinger.net/", "", "x64", NONE),
    url("DirectX Runtime", "system", "https://download.microsoft.com/download/1/7/1/1718CCC4-6315-4D8E-9543-8E28A4E18C4C/dxwebsetup.exe", "", &["/Q"]).signed("Microsoft Corporation"),
    url(".NET Desktop 8", "system", "https://aka.ms/dotnet/8.0/windowsdesktop-runtime-win-x64.exe", "", &["/install", "/quiet", "/norestart"]).signed(".NET"),
    url(".NET Desktop 10", "system", "https://aka.ms/dotnet/10.0/windowsdesktop-runtime-win-x64.exe", "", &["/install", "/quiet", "/norestart"]).signed(".NET"),
    page("CrystalDiskInfo", "hw", "https://sourceforge.net/projects/crystaldiskinfo/rss?path=/", "*/crystaldiskinfo*.exe/download !shizuku !aoi !kureikei !ads", "*/crystaldiskinfo*.zip/download !shizuku !aoi !kureikei !src", INNO).signed("CrystalMark Inc."),
    gh("TranslucentTB", "tools", "TranslucentTB/TranslucentTB", "bundle.msixbundle", "translucenttb-portable-x64.zip", NONE),
    gh("zapret", "net", "Flowseal/zapret-discord-youtube", "", "zapret-discord-youtube-*.zip", NONE),
    gh("Happ", "net", "Happ-proxy/happ-desktop", "setup-happ.x64.exe", "", INNO).signed("Flyfrog LLC"),
    page("CRU", "hw", "https://www.monitortests.com/forum/Thread-Custom-Resolution-Utility-CRU", "", "*/download/cru/cru-*.zip !src", NONE),
    gh("Profile Inspector", "hw", "Orbmu2k/nvidiaProfileInspector", "", "nvidiaprofileinspector.zip", NONE),
    page("Soundkeeper", "media", "https://veg.by/ru/projects/soundkeeper/", "", "soundkeeper.7z", NONE),
    app("GPU-Z", "hw", Src::Tpu("techpowerup-gpu-z"), "", "*", NONE).signed("TechPowerUp LLC"),
    page("HWiNFO", "hw", "https://www.sac.sk/files.php?d=13&l=H", "*/utildiag/hwi_*x.exe", "*/utildiag/hwi_*.zip", INNO).signed("REALiX, s.r.o."),
    page("Python", "dev", "https://www.python.org/downloads/windows/", "python-*-amd64.exe !0a !0b !0rc", "", &["/quiet", "InstallAllUsers=1", "PrependPath=1"]).signed("Python Software Foundation"),
    app("Node.js", "dev", Src::Node, "*.msi", "*.zip", NONE).signed("OpenJS Foundation"),
    url("GitHub Desktop", "dev", "https://central.github.com/deployments/desktop/desktop/latest/win32", "", &["--silent"]).user().signed("GitHub, Inc."),
    url("Rust", "dev", "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe", "", &["-y"]).user(),
    url("VS Code", "dev", "https://code.visualstudio.com/sha/download?build=stable&os=win32-x64", "https://code.visualstudio.com/sha/download?build=stable&os=win32-x64-archive", &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/MERGETASKS=!runcode"]).signed("Microsoft Corporation"),
    app("Claude", "ai", Src::Winget("Anthropic.Claude"), "*/x64/*.exe", "", &["--silent"]).user().signed("Anthropic, PBC"),
    page("Antigravity", "ai", "https://antigravity.google/download", "*/windows-x64/antigravity-x64.exe", "", NSIS).user().signed("Google LLC"),
    page("Antigravity IDE", "ai", "https://antigravity.google/download", "*/windows-x64/antigravity%20ide.exe", "", &["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/MERGETASKS=!runcode"]).user().signed("Google LLC"),
    gh("OpenCode", "ai", "anomalyco/opencode", "opencode-desktop-win-x64.exe", "", NSIS).user().signed("Anomaly Innovations, Inc https://anoma.ly/"),
    app("ChatGPT", "ai", Src::Winget("OpenAI.ChatGPT"), "*-x64.msix", "", NONE),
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
            "Google Chrome" => "браузер от Google",
            "Firefox" => "браузер от Mozilla",
            "Brave" => "браузер на Chromium со встроенной блокировкой рекламы",
            "Helium" => "лёгкий приватный браузер на Chromium, uBlock встроен",
            "Telegram" => "мессенджер",
            "freshGram" => "форк Telegram с кастомизацией и плагинами",
            "Discord" => "голосовые и текстовые чаты",
            "└ Vencord" => "мод для Discord: плагины и темы",
            "LocalSend" => "передача файлов между устройствами по локальной сети",
            "AnyDesk" => "удалённый доступ к ПК",
            "RustDesk" => "удалённый доступ с открытым кодом",
            "Spotify" => "музыкальный стриминг",
            "└ Spicetify" => "темы и расширения для Spotify, ставит маркетплейс",
            "SoundCloud RPC" => "клиент SoundCloud со статусом в Discord и без рекламы",
            "VLC" => "видеоплеер, открывает почти любой формат",
            "foobar2000" => "лёгкий аудиоплеер",
            "Equalizer APO" => "системный эквалайзер для всего звука",
            "OBS Studio" => "запись экрана и стримы",
            "ShareX" => "скриншоты и запись экрана",
            "Shutter Encoder" => "конвертер видео и аудио",
            "LosslessCut" => "быстрая обрезка видео без перекодирования",
            "ImageGlass" => "просмотрщик картинок",
            "qBittorrent" => "торрент-клиент без рекламы",
            "7-Zip" => "архиватор",
            "Everything" => "мгновенный поиск файлов по всем дискам",
            "Notepad++" => "текстовый редактор",
            "Filee" => "офлайн-конвертер файлов: картинки, документы, видео, аудио",
            "AutoHotkey" => "скрипты для горячих клавиш и автоматизации",
            "WizTree" => "показывает, что занимает место на диске",
            "Rufus" => "запись загрузочных флешек",
            "Ventoy" => "мультизагрузочная флешка: кидаешь iso и грузишься",
            "Git" => "система контроля версий",
            "Windows Terminal" => "терминал от Microsoft с вкладками",
            "NVIDIA App" => "драйверы и настройки для видеокарт NVIDIA",
            "AMD Adrenalin" => "драйверы и настройки для видеокарт AMD",
            "NVCleanstall" => "установка драйвера NVIDIA без лишних компонентов",
            "DDU" => "полное удаление видеодрайвера",
            "MSI Afterburner" => "разгон видеокарты и мониторинг в играх",
            "CPU-Z" => "информация о процессоре, памяти и плате",
            "HWMonitor" => "температуры, напряжения и обороты",
            "LatencyMon" => "ищет драйверы, из-за которых хрипит звук и лагает система",
            "NGENUITY" => "настройка девайсов HyperX",
            "NGENUITY Legacy" => "старая версия NGENUITY для старых девайсов HyperX",
            "Battery Monitor" => "заряд беспроводных девайсов в трее",
            "Steam" => "магазин и лаунчер игр",
            "Epic Games" => "магазин и лаунчер игр от Epic",
            "Prism Launcher" => "лаунчер Minecraft с несколькими сборками",
            "Modrinth App" => "лаунчер Minecraft с модами из Modrinth",
            "16Launcher" => "лаунчер Minecraft с менеджером модов",
            "Lunar Client" => "клиент Minecraft для PvP с FPS-бустом",
            "VC++ Redist" => "библиотеки, без которых не запускаются многие игры и проги",
            "System Informer" => "продвинутый диспетчер задач",
            "Process Lasso" => "управление приоритетами и ядрами процессов",
            "BCUninstaller" => "массовое удаление программ с остатками",
            "Autoruns" => "всё, что запускается вместе с Windows",
            "TaskSlinger" => "замена диспетчера задач",
            "DirectX Runtime" => "старые библиотеки DirectX 9–11, нужны многим играм",
            ".NET Desktop 8" => "среда .NET 8 для программ, которые её требуют",
            ".NET Desktop 10" => "среда .NET 10 для программ, которые её требуют",
            "CrystalDiskInfo" => "здоровье и температура SSD и HDD",
            "TranslucentTB" => "прозрачная панель задач",
            "zapret" => "обход блокировок Discord и YouTube без VPN, запуск general.bat от админа",
            "└ Peace" => "удобный интерфейс для Equalizer APO, установщик спросит настройки",
            "CRU" => "разгон частоты монитора и свои разрешения",
            "Profile Inspector" => "скрытые настройки драйвера NVIDIA для каждой игры",
            "Soundkeeper" => "не даёт звуковой карте засыпать: нет щелчков и обрезанного начала звука",
            "GPU-Z" =>"всё о видеокарте: чип, память, частоты, датчики",
            "HWiNFO" => "самый подробный мониторинг и информация о железе",
            "Python" => "язык программирования, ставится в PATH",
            "Node.js" => "JavaScript вне браузера, последняя LTS-версия",
            "GitHub Desktop" => "Git с нормальным интерфейсом",
            "Rust" => "язык Rust через rustup",
            "VS Code" => "редактор кода от Microsoft",
            "Claude" => "приложение Claude для Windows",
            "Antigravity" => "агенты для кода от Google",
            "Antigravity IDE" => "редактор кода с ИИ-агентами от Google",
            "ChatGPT" => "приложение ChatGPT для Windows",
            "CurseForge" => "моды и сборки для Minecraft и других игр, без Overwolf",
            "OpenAugustus+" => "клиент Minecraft 1.8.9, запуск через загрузчик .bat",
            "OpenCode" =>"ИИ-агент для кода с открытым исходником",
            "Happ" =>"VPN-клиент для подписок и ключей vless, vmess и других",
            "Dark Reader" => "тёмная тема для любых сайтов",
            "Enhancer for YouTube" => "настройки плеера YouTube: громкость, скорость, кино-режим",
            "Privacy Badger" => "блокирует трекеры от EFF",
            "Proton Pass" => "менеджер паролей от Proton",
            "Save image as Type" => "сохранение картинок в png, jpg или webp через пкм",
            "SponsorBlock" => "пропускает спонсорские вставки на YouTube",
            "Tampermonkey" => "запуск пользовательских скриптов на сайтах",
            "TWP - Translate Web Pages" => "перевод страниц целиком",
            "Ghostery" => "блокировщик рекламы и трекеров",
            "Urban VPN Proxy" => "бесплатный VPN; по данным исследователей, собирает переписки с ИИ-чатами",
            _ => "",
        }
    }
}
