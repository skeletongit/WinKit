use crate::catalog::{APPS, App, Src};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::LazyLock,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn agent(redirects: u32) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .redirects(redirects)
        .https_only(true)
        .user_agent("winkit")
        .tls_connector(std::sync::Arc::new(native_tls::TlsConnector::new().expect("windows tls")))
        .build()
}

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| agent(8));
static NOREDIR: LazyLock<ureq::Agent> = LazyLock::new(|| agent(0));

#[derive(Clone, Debug)]
pub struct Rel {
    /// Empty when the links do not tell it, see `version`.
    pub ver: String,
    pub inst: Option<String>,
    pub port: Option<String>,
}

pub fn resolve(app: &App) -> R<Rel> {
    let (ver, files) = match app.src {
        Src::Url => {
            let opt = |s: &str| (!s.is_empty()).then(|| s.to_string());
            return Ok(Rel { ver: String::new(), inst: opt(app.inst), port: opt(app.port) });
        }
        Src::Page(url) => {
            // a page may link elsewhere: leave its own site only when the signature will be checked
            let signed = !app.signer.is_empty() && app.port.is_empty();
            let files = links(&get(url)?, url).into_iter().filter(|u| signed || site(u) == site(url)).collect();
            (String::new(), files)
        }
        Src::Gh(repo) => {
            let (tag, files) = gh(repo)?;
            (tag.trim_start_matches(|c: char| !c.is_ascii_digit()).to_string(), files)
        }
        Src::Tpu(slug) => tpu(slug)?,
        Src::Yml(url) => yml(url)?,
        Src::Winget(id) => winget(id)?,
        Src::Node => node()?,
        Src::Firefox => firefox()?,
        Src::Ext(id) => return Ok(Rel { ver: String::new(), inst: Some(id.into()), port: None }),
    };
    let pick = |pat: &str| pick(&files, pat).map(|u| u.replacen(app.swap.0, app.swap.1, 1));
    let (inst, port) = (pick(app.inst), pick(app.port));
    let found = inst.as_ref().or(port.as_ref()).ok_or("no matching file in latest release")?;
    let ver = if ver.is_empty() { ver_of(found).unwrap_or_default() } else { ver };
    Ok(Rel { ver, inst, port })
}

fn get(url: &str) -> R<String> {
    Ok(AGENT.get(url).call()?.into_string()?)
}

fn gh(repo: &str) -> R<(String, Vec<String>)> {
    gh_html(repo).or_else(|_| gh_api(repo))
}

fn gh_api(repo: &str) -> R<(String, Vec<String>)> {
    let v: serde_json::Value = AGENT.get(&format!("https://api.github.com/repos/{repo}/releases/latest")).call()?.into_json()?;
    let tag = v["tag_name"].as_str().ok_or("no tag")?.to_string();
    let urls = v["assets"].as_array().ok_or("no assets")?.iter().filter_map(|a| a["browser_download_url"].as_str().map(String::from)).collect();
    Ok((tag, urls))
}

/// Tag of the latest release and the html list of its files.
fn gh_page(repo: &str) -> R<(String, String)> {
    let r = AGENT.get(&format!("https://github.com/{repo}/releases/latest")).call()?;
    let tag = r.get_url().split_once("/releases/tag/").ok_or("no release")?.1.to_string();
    let html = get(&format!("https://github.com/{repo}/releases/expanded_assets/{tag}"))?;
    Ok((tag, html))
}

fn gh_html(repo: &str) -> R<(String, Vec<String>)> {
    let (tag, html) = gh_page(repo)?;
    let urls = links(&html, "https://github.com/").into_iter().filter(|u| u.contains("/releases/download/")).collect();
    Ok((tag, urls))
}

fn tpu(slug: &str) -> R<(String, Vec<String>)> {
    let page = format!("https://www.techpowerup.com/download/{slug}/");
    let html = get(&page)?;
    let id = html.split("name=\"id\" value=\"").nth(1).and_then(|s| s.split('"').next()).ok_or("no download id")?;
    let r = NOREDIR.post(&page).send_form(&[("id", id), ("server_id", "25")])?;
    Ok((String::new(), vec![r.header("location").ok_or("no mirror")?.to_string()]))
}

fn yml(url: &str) -> R<(String, Vec<String>)> {
    let (y, base) = (get(url)?, &url[..url.rfind('/').map_or(0, |i| i + 1)]);
    let val = |k: &str| y.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().trim_matches(['\'', '"']).to_string());
    Ok((val("version:").unwrap_or_default(), vec![format!("{base}{}", val("path:").ok_or("no path in yml")?)]))
}

fn node() -> R<(String, Vec<String>)> {
    let v: serde_json::Value = AGENT.get("https://nodejs.org/dist/index.json").call()?.into_json()?;
    let ver = v.as_array().and_then(|a| a.iter().find(|r| r["lts"].is_string())).and_then(|r| r["version"].as_str()).ok_or("no lts release")?;
    let base = format!("https://nodejs.org/dist/{ver}/node-{ver}");
    Ok((ver.trim_start_matches('v').into(), vec![format!("{base}-x64.msi"), format!("{base}-win-x64.zip")]))
}

fn locale() -> String {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize])
}

fn firefox() -> R<(String, Vec<String>)> {
    let loc = locale();
    let url = [loc.as_str(), loc.split('-').next().unwrap_or(""), "en-US"]
        .iter()
        .filter_map(|l| NOREDIR.get(&format!("https://download.mozilla.org/?product=firefox-latest-ssl&os=win64&lang={l}")).call().ok())
        .find_map(|r| r.header("location").map(String::from))
        .ok_or("no firefox download")?;
    let ver = url.split("/releases/").nth(1).and_then(|s| s.split('/').next()).unwrap_or_default().to_string();
    Ok((ver, vec![url]))
}

fn winget(id: &str) -> R<(String, Vec<String>)> {
    let p = format!("manifests/{}/{}", id[..1].to_lowercase(), id.replace('.', "/"));
    let html = get(&format!("https://github.com/microsoft/winget-pkgs/tree/master/{p}"))?;
    let ver = html
        .split(&format!("\"path\":\"{p}/"))
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()) && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .max_by_key(|v| nums(v))
        .ok_or("no version in winget")?
        .to_string();
    let y = get(&format!("https://raw.githubusercontent.com/microsoft/winget-pkgs/master/{p}/{ver}/{id}.installer.yaml"))?;
    Ok((ver, y.lines().filter_map(|l| l.trim().strip_prefix("InstallerUrl:")).map(|u| u.trim().to_string()).collect()))
}

fn links(html: &str, base: &str) -> Vec<String> {
    let origin = origin(base);
    let dir = &base[..base.rfind('/').map_or(base.len(), |i| i + 1)];
    let href = html.split("href=").skip(1).filter_map(|s| {
        match s.chars().next()? {
            q @ ('"' | '\'') => s[1..].split_once(q).map(|p| p.0),
            _ => s.split(|c: char| c.is_whitespace() || c == '>').next(), // quotes are optional in html
        }
    });
    let rss = html.split("<link>").skip(1).filter_map(|s| s.split("</link>").next());
    // a json page has bare links in quotes
    let json = html.split('"').filter(|s| html.starts_with('{') && s.starts_with("https://"));
    href.chain(rss)
        .chain(json)
        .map(|h| h.trim().replace("&amp;", "&"))
        .map(|h| match h {
            h if h.starts_with("http") => h,
            h if h.starts_with("//") => format!("https:{h}"),
            h if h.starts_with('/') => format!("{origin}{h}"),
            h => format!("{dir}{h}"),
        })
        .collect()
}

fn origin(url: &str) -> String {
    url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/")
}

fn site(url: &str) -> String {
    let host = url.split('/').nth(2).unwrap_or_default().to_lowercase();
    let mut parts: Vec<&str> = host.rsplit('.').take(2).collect();
    parts.reverse();
    parts.join(".")
}

fn nums(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect()
}

fn ver_of(url: &str) -> Option<String> {
    ver_in(url.split('?').next()?.splitn(4, '/').nth(3)?)
}

fn ver_in(path: &str) -> Option<String> {
    path.trim_end_matches(".7z")
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|s| s.trim_matches('.'))
        .filter(|s| s.contains('.') && s.starts_with(|c: char| c.is_ascii_digit()))
        .max_by_key(|s| s.len())
        .map(String::from)
}

/// Version of an app whose links do not tell it.
pub fn version(app: &App, rel: &Rel) -> Option<String> {
    if let Src::Ext(id) = app.src {
        let xml = get(&format!("{STORE}?response=updatecheck&prodversion=143.0&acceptformat=crx3&x=id%3D{id}%26uc")).ok()?;
        return number(xml.split_once("<updatecheck")?.1.split_once(" version=\"")?.1);
    }
    if let Some((url, before)) = app.ver_page() {
        return number(get(url).ok()?.replace('\r', "").split_once(before)?.1);
    }
    remote_version(rel.inst.as_ref().or(rel.port.as_ref())?)
}

/// Version of a Firefox addon.
pub fn amo_version(slug: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(&get(&format!("https://addons.mozilla.org/api/v5/addons/addon/{slug}/")).ok()?).ok()?;
    v["current_version"]["version"].as_str().map(String::from)
}

/// Dotted number at the start of the text, without zeros nobody shows: "7.40.0.0" is 7.40.
fn number(s: &str) -> Option<String> {
    let s = s.trim_start();
    let mut v = s[..s.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(s.len())].trim_matches('.');
    while v.matches('.').count() > 1 && v.ends_with(".0") {
        v = &v[..v.len() - 2];
    }
    v.contains('.').then(|| v.to_string())
}

/// Reads the version from the final file name or, a few kilobytes at a time, from the exe itself.
fn remote_version(url: &str) -> Option<String> {
    let range = |url: &str, from: usize, len: usize| {
        let r = AGENT.get(url).set("Accept-Encoding", "identity").set("Range", &format!("bytes={from}-{}", from + len - 1)).call().ok()?;
        let (at, whole, name) = (r.get_url().to_string(), r.status() != 206, r.header("content-disposition").and_then(ver_in));
        let mut buf = vec![];
        r.into_reader().take(len as u64).read_to_end(&mut buf).ok()?;
        Some((at, whole, name, buf))
    };
    let (url, whole, name, head) = range(url, 0, 4096)?;
    if let Some(v) = name.or_else(|| ver_of(&url)) {
        return Some(v);
    }
    let part = |from: usize, len: usize| range(&url, from, len).filter(|r| !r.1).map(|r| r.3);
    let (start, rva) = resources(&head).filter(|_| !whole)?;
    let (at, len) = version_block(&part(start, 1 << 16)?)?;
    exe_version(&part(start + at.checked_sub(rva)?, len.min(1 << 16))?)
}

fn int(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// Where the resource section of an exe is: offset in the file and address in memory.
fn resources(head: &[u8]) -> Option<(usize, usize)> {
    let pe = int(head, 0x3c).filter(|_| head.starts_with(b"MZ"))?;
    let table = pe + 24 + (int(head, pe + 20)? & 0xffff);
    let count = int(head, pe + 4)? >> 16;
    let at = (0..count).map(|i| table + i * 40).find(|&at| head.get(at..at + 6) == Some(b".rsrc\0"))?;
    Some((int(head, at + 20)?, int(head, at + 12)?))
}

/// Address in memory and size of the version block, from the tree at the start of the resource section.
fn version_block(rsrc: &[u8]) -> Option<(usize, usize)> {
    let entries = |dir: usize| {
        let n = int(rsrc, dir + 12)?;
        Some((0..(n & 0xffff) + (n >> 16)).map(move |i| dir + 16 + i * 8))
    };
    // type 16 is a version, then its first name and first language
    let mut at = entries(0)?.find(|&e| int(rsrc, e) == Some(16))?;
    for _ in 0..2 {
        at = entries(int(rsrc, at + 4)? & 0x7fff_ffff)?.next()?;
    }
    let data = int(rsrc, at + 4)?;
    Some((int(rsrc, data)?, int(rsrc, data + 4)?))
}

fn exe_version(block: &[u8]) -> Option<String> {
    let text = String::from_utf16_lossy(&block.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).collect::<Vec<_>>());
    let value = |key: &str| number(text.split_once(key)?.1.trim_start_matches('\0'));
    [value("FileVersion\0"), value("ProductVersion\0")].into_iter().flatten().max_by_key(|v| v.len())
}

fn pick(files: &[String], pat: &str) -> Option<String> {
    let mut words = pat.split(' ');
    let g = words.next().filter(|g| !g.is_empty())?;
    let ex: Vec<String> = words.filter_map(|w| w.strip_prefix('!')).map(str::to_lowercase).collect();
    files
        .iter()
        .filter(|u| glob(g, if g.contains('/') { u } else { file_name(u) }) && !ex.iter().any(|e| u.to_lowercase().contains(e.as_str())))
        .max_by(|a, b| nums(a).cmp(&nums(b)).then(b.len().cmp(&a.len())))
        .map(|u| u.replace(' ', "%20").replace('[', "%5B").replace(']', "%5D"))
}

pub fn file_name(url: &str) -> &str {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    path.rsplit('/').next().unwrap_or(path)
}

pub fn glob(pat: &str, s: &str) -> bool {
    let (pat, s) = (pat.to_lowercase(), s.to_lowercase());
    let parts: Vec<&str> = pat.split('*').collect();
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if parts.len() == 1 {
        return pat == s;
    }
    if s.len() < first.len() + last.len() || !s.starts_with(first) || !s.ends_with(last) {
        return false;
    }
    let mut rest = &s[first.len()..s.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    true
}

fn open(url: &str) -> R<ureq::Response> {
    let file = |r: ureq::Response| -> R<ureq::Response> {
        match r.content_type().starts_with("text/html") {
            true => Err("site returned a web page instead of the file".into()),
            false => Ok(r),
        }
    };
    AGENT.get(url).call().map_err(Into::into).and_then(file).or_else(|_| file(AGENT.get(url).set("Referer", &format!("{}/", origin(url))).call()?))
}

pub fn download(url: &str, dir: &Path, prog: &dyn Fn(u64, u64)) -> R<PathBuf> {
    let r = open(url)?;
    let mut name = r
        .header("content-disposition")
        .and_then(|h| h.split("filename=").nth(1))
        .map(|s| s.split(';').next().unwrap_or(s).trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty() && !s.starts_with('.') && !s.contains(['/', '\\', ':']))
        .unwrap_or_else(|| file_name(r.get_url()).replace("%20", " "));
    if ![".exe", ".msi", ".zip", ".7z", ".msix", ".msixbundle", ".bat", ".jar"].iter().any(|e| name.to_lowercase().ends_with(e)) {
        name.push_str(".exe");
    }
    let total = r.header("content-length").and_then(|s| s.parse().ok()).unwrap_or(0);
    let path = dir.join(name);
    let (mut rd, mut f) = (r.into_reader(), fs::File::create(&path)?);
    let (mut buf, mut done) = (vec![0; 1 << 16], 0u64);
    loop {
        let n = rd.read(&mut buf)?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n])?;
        done += n as u64;
        prog(done, total);
    }
    if total > 0 && done != total {
        return Err("download interrupted".into());
    }
    Ok(path)
}

fn is(file: &Path, ext: &str) -> bool {
    file.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

const STORE: &str = "https://clients2.google.com/service/update2/crx";
const POLICY: [&str; 2] = [r"SOFTWARE\Policies\Google\Chrome", r"SOFTWARE\Policies\BraveSoftware\Brave"];
const HELIUM_POLICY: &str = r"SOFTWARE\Policies\Helium";
const FIREFOX_POLICY: &str = r"SOFTWARE\Policies\Mozilla\Firefox";
const HKLM: isize = 0x8000_0002u32 as i32 as isize;
const HKCU: isize = 0x8000_0001u32 as i32 as isize;
const VALUE: &str = "ExtensionSettings";

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(key: isize, sub: *const u16, val: *const u16, flags: u32, ty: *mut u32, data: *mut u8, len: *mut u32) -> i32;
    fn RegSetKeyValueW(key: isize, sub: *const u16, val: *const u16, ty: u32, data: *const u8, len: u32) -> i32;
    fn RegDeleteKeyValueW(key: isize, sub: *const u16, val: *const u16) -> i32;
    fn RegDeleteKeyW(key: isize, sub: *const u16) -> i32;
    fn RegOpenKeyExW(key: isize, sub: *const u16, options: u32, access: u32, out: *mut isize) -> i32;
    fn RegEnumKeyExW(key: isize, i: u32, name: *mut u16, len: *mut u32, reserved: usize, class: usize, class_len: usize, time: usize) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}

#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptHash(alg: isize, secret: *const u8, secret_len: u32, data: *const u8, len: u32, out: *mut u8, out_len: u32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
    fn GetSystemWindowsDirectoryW(buf: *mut u16, len: u32) -> u32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetSpecialFolderPathW(hwnd: isize, buf: *mut u16, csidl: i32, create: i32) -> i32;
}

/// Full path to a system tool: a bare name would be looked up next to winkit.exe first, and an environment variable can be changed by the user.
fn system(rel: &str) -> PathBuf {
    let mut buf = [0u16; 260];
    let n = unsafe { GetSystemWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) };
    PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])).join(rel)
}

fn program_files() -> R<PathBuf> {
    let mut buf = [0u16; 260];
    match unsafe { SHGetSpecialFolderPathW(0, buf.as_mut_ptr(), 0x26, 0) } {
        0 => Err("no Program Files folder".into()),
        _ => Ok(String::from_utf16_lossy(&buf).trim_end_matches('\0').into()),
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn reg_ok(r: i32) -> R<()> {
    if r == 0 { Ok(()) } else { Err(format!("registry error {r}").into()) }
}

fn reg_str(root: isize, key: &str, value: &str) -> R<Option<String>> {
    let (k, v, mut len) = (wide(key), wide(value), 0u32);
    let get = |buf: *mut u8, len: &mut u32| unsafe { RegGetValueW(root, k.as_ptr(), v.as_ptr(), 2, std::ptr::null_mut(), buf, len) };
    match get(std::ptr::null_mut(), &mut len) {
        2 => return Ok(None),
        r => reg_ok(r)?,
    }
    let mut buf = vec![0u16; len as usize / 2 + 1];
    reg_ok(get(buf.as_mut_ptr().cast(), &mut len))?;
    Ok(Some(String::from_utf16_lossy(&buf).trim_end_matches('\0').to_string()))
}

fn reg_keys(root: isize, path: &str) -> Vec<String> {
    let (mut key, mut out) = (0, vec![]);
    // 0x20019: KEY_READ
    if unsafe { RegOpenKeyExW(root, wide(path).as_ptr(), 0, 0x20019, &mut key) } != 0 {
        return out;
    }
    loop {
        let (mut buf, mut len) = ([0u16; 256], 256);
        if unsafe { RegEnumKeyExW(key, out.len() as u32, buf.as_mut_ptr(), &mut len, 0, 0, 0, 0) } != 0 {
            break;
        }
        out.push(String::from_utf16_lossy(&buf[..len as usize]));
    }
    unsafe { RegCloseKey(key) };
    out
}

/// Program name without what follows it: "7-Zip 26.06 (x64)" is "7-Zip".
pub fn bare(entry: &str) -> &str {
    let tail = |s: &str| {
        let s = s.to_lowercase();
        s.starts_with(|c: char| c == '(' || c.is_ascii_digit()) || s.starts_with("version ") || s.strip_prefix('v').is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()))
    };
    entry.match_indices(' ').find(|(i, _)| tail(&entry[i + 1..])).map_or(entry, |(i, _)| &entry[..i])
}

/// For each app: is it in the Windows list of programs or unpacked into the portable dir.
pub fn installed(dir: &Path) -> Vec<bool> {
    let list = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    let list32 = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut names = reg_keys(HKCU, r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages");
    for (root, path) in [(HKLM, list), (HKLM, list32), (HKCU, list)] {
        names.extend(reg_keys(root, path).iter().filter_map(|k| reg_str(root, &format!(r"{path}\{k}"), "DisplayName").ok()?));
    }
    let unpacked = |a: &App| dir.is_absolute() && fs::read_dir(dir.join(a.folder())).is_ok_and(|mut d| d.next().is_some());
    APPS.iter().map(|a| a.cat != "ext" && (names.iter().any(|n| a.is(n)) || unpacked(a))).collect()
}

const REPO: &str = "skeletongit/WinKit";

#[derive(Clone, Debug)]
pub struct Update {
    pub ver: String,
    pub url: String,
    pub sha: String,
}

/// File from the latest release with the checksum GitHub shows for it.
fn asset(repo: &str, name: &str) -> R<Update> {
    let (tag, html) = gh_page(repo)?;
    let item = html.split(&format!("/{name}\"")).nth(1).and_then(|s| s.split("</li>").next()).ok_or("no such file in the release")?;
    let sha = item.split("sha256:").nth(1).and_then(|s| s.get(..64)).filter(|s| s.chars().all(|c| c.is_ascii_hexdigit())).ok_or("no checksum")?;
    Ok(Update { url: format!("https://github.com/{repo}/releases/download/{tag}/{name}"), sha: sha.to_lowercase(), ver: tag })
}

pub fn newer() -> R<Option<Update>> {
    let u = asset(REPO, "WinKit.exe")?;
    Ok((nums(&u.ver) > nums(env!("CARGO_PKG_VERSION"))).then_some(u))
}

fn sha256(data: &[u8]) -> R<String> {
    let mut out = [0u8; 32];
    // 0x41: BCRYPT_SHA256_ALG_HANDLE
    match unsafe { BCryptHash(0x41, std::ptr::null(), 0, data.as_ptr(), data.len().try_into()?, out.as_mut_ptr(), 32) } {
        0 => Ok(out.iter().map(|b| format!("{b:02x}")).collect()),
        e => Err(format!("sha256 error {e:#x}").into()),
    }
}

fn beside(exe: &Path, ext: &str) -> PathBuf {
    let mut p = exe.as_os_str().to_owned();
    p.push(ext);
    p.into()
}

/// A running exe cannot be overwritten, but it can be renamed.
fn swap(exe: &Path, new: &[u8]) -> R<()> {
    let (old, tmp) = (beside(exe, ".old"), beside(exe, ".new"));
    fs::write(&tmp, new)?;
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old)?;
    fs::rename(&tmp, exe).inspect_err(|_| drop(fs::rename(&old, exe)))?;
    Ok(())
}

/// Replaces this exe with the new version and starts it. The caller should exit right after.
pub fn update(u: &Update, prog: &dyn Fn(u64, u64)) -> R<()> {
    let dir = stage()?;
    let new = download(&u.url, &dir, prog).and_then(|f| Ok(fs::read(f)?));
    unstage(&dir);
    let new = new?;
    if sha256(&new)? != u.sha {
        return Err("checksum does not match".into());
    }
    let exe = std::env::current_exe()?;
    swap(&exe, &new)?;
    Command::new(exe).spawn()?;
    Ok(())
}

/// Removes the previous version left by an update, it may still be closing.
pub fn cleanup() {
    let Ok(old) = std::env::current_exe().map(|e| beside(&e, ".old")) else { return };
    for _ in 0..20 {
        if !old.exists() || fs::remove_file(&old).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(500));
    }
}

fn ext_merge(old: Option<&str>, id: &str, entry: Option<serde_json::Value>) -> R<(String, bool)> {
    let mut map: serde_json::Map<String, serde_json::Value> = match old {
        Some(s) if !s.trim().is_empty() => serde_json::from_str(s).map_err(|_| "existing ExtensionSettings policy is not valid json")?,
        _ => Default::default(),
    };
    let changed = match entry {
        Some(e) => {
            map.insert(id.into(), e);
            true
        }
        None => map.remove(id).is_some(),
    };
    Ok((serde_json::Value::Object(map).to_string(), changed))
}

fn chromium() -> serde_json::Value {
    serde_json::json!({ "installation_mode": "normal_installed", "update_url": STORE })
}

fn amo(slug: &str) -> serde_json::Value {
    serde_json::json!({ "installation_mode": "normal_installed", "install_url": format!("https://addons.mozilla.org/firefox/downloads/latest/{slug}/latest.xpi") })
}

fn policy(key: &str, id: &str, entry: Option<serde_json::Value>) -> R<bool> {
    let old = reg_str(HKLM, key, VALUE)?;
    let (s, changed) = ext_merge(old.as_deref(), id, entry)?;
    let (k, v) = (wide(key), wide(VALUE));
    if s == "{}" {
        if old.is_some() {
            reg_ok(unsafe { RegDeleteKeyValueW(HKLM, k.as_ptr(), v.as_ptr()) })?;
        }
    } else if changed {
        let data = wide(&s);
        reg_ok(unsafe { RegSetKeyValueW(HKLM, k.as_ptr(), v.as_ptr(), 1, data.as_ptr().cast(), (data.len() * 2) as u32) })?;
    }
    Ok(changed)
}

fn external(id: &str, on: bool) -> R<bool> {
    let key = wide(&format!(r"Software\Google\Chrome\Extensions\{id}"));
    if on {
        let data = wide(STORE);
        reg_ok(unsafe { RegSetKeyValueW(HKCU, key.as_ptr(), wide("update_url").as_ptr(), 1, data.as_ptr().cast(), (data.len() * 2) as u32) })?;
        return Ok(true);
    }
    match unsafe { RegDeleteKeyW(HKCU, key.as_ptr()) } {
        2 => Ok(false),
        r => reg_ok(r).map(|_| true),
    }
}

pub fn set_ext(id: &str, gecko: Option<(&str, &str)>, [chrome, brave, helium, firefox]: [bool; 4], on: bool) -> R<()> {
    if !(chrome || brave || helium || firefox) {
        return Err("no browser selected".into());
    }
    if firefox && gecko.is_none() && !(chrome || brave || helium) {
        return Err("no firefox version".into());
    }
    let mut hit = false;
    for (key, _) in POLICY.iter().zip([chrome, brave]).filter(|k| k.1) {
        hit |= policy(key, id, on.then(chromium))?;
    }
    if helium {
        hit |= policy(HELIUM_POLICY, id, None)?;
        hit |= external(id, on)?;
    }
    if let (true, Some((slug, guid))) = (firefox, gecko) {
        hit |= policy(FIREFOX_POLICY, guid, on.then(|| amo(slug)))?;
    }
    if !hit {
        return Err("was not added by winkit, remove it in the browser".into());
    }
    Ok(())
}

/// Opens a page in the user's browser, without passing on admin rights.
pub fn open_page(url: &str) -> R<()> {
    Command::new(system("explorer.exe")).arg(url).spawn()?;
    Ok(())
}

fn exit_ok(code: i32) -> R<()> {
    match code {
        0 | 1638 | 1641 | 3010 => Ok(()),
        c => Err(format!("installer exit code {c}").into()),
    }
}

fn signed_by(file: &Path, who: &str) -> R<()> {
    use std::os::windows::process::CommandExt;
    let path = file.display().to_string().replace('\'', "''");
    let out = Command::new(system(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoProfile", "-Command", &format!("[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false; $s = Get-AuthenticodeSignature -LiteralPath '{path}'; if ($s.SignerCertificate) {{ \"$($s.Status)|$($s.SignerCertificate.GetNameInfo('SimpleName', $false))\" }} else {{ $s.Status }}")])
        .env("PSModulePath", system(r"System32\WindowsPowerShell\v1.0\Modules")) // system modules only: not the user's, not PowerShell 7's
        .creation_flags(0x0800_0000)
        .output()?;
    let s = String::from_utf8_lossy(&out.stdout);
    match s.trim().split_once('|') {
        Some(("Valid", name)) if name == who => Ok(()),
        _ => Err(format!("signature check failed: {}", s.trim()).into()),
    }
}

/// Fresh folder only admins can write to, so nothing can swap a file between its signature check and its launch.
pub fn stage() -> R<PathBuf> {
    let root = program_files()?.join(r"WinKit\tmp");
    for old in fs::read_dir(&root).into_iter().flatten().flatten() {
        // another running copy may still use a recent one
        if old.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d > Duration::from_secs(86400))) {
            let _ = fs::remove_dir_all(old.path());
        }
    }
    let dir = root.join(std::process::id().to_string());
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn unstage(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
    // these two only go when empty
    let _ = dir.ancestors().skip(1).take(2).try_for_each(fs::remove_dir);
}

fn checked(file: &Path, signer: &str) -> R<PathBuf> {
    if is(file, "zip") {
        let dir = file.with_extension("");
        unpack(file, &dir)?;
        let exe = fs::read_dir(&dir)?.flatten().map(|e| e.path()).find(|p| is(p, "exe")).ok_or("no installer in archive")?;
        return checked(&exe, signer);
    }
    if !signer.is_empty() {
        signed_by(file, signer)?;
    }
    Ok(file.to_path_buf())
}

pub fn portable(file: &Path, dest: &Path, signer: &str) -> R<()> {
    if is(file, "exe") {
        checked(file, signer)?;
    }
    unpack(file, dest)
}

pub fn install(file: &Path, args: &[&str], user: bool, signer: &str) -> R<()> {
    let file = &checked(file, signer)?;
    if is(file, "msix") || is(file, "msixbundle") {
        return run_user(&format!("powershell -NoProfile -Command \"Add-AppxPackage -Path '{}'\"", file.display().to_string().replace('\'', "''")));
    }
    if user {
        return run_user(&format!("\"{}\" {}", file.display(), args.join(" ")));
    }
    let st = if is(file, "msi") {
        let run = || Command::new(system(r"System32\msiexec.exe")).arg("/i").arg(file).args(["/qn", "/norestart"]).status();
        let (mut st, start) = (run()?, Instant::now());
        // 1618: another installation is running
        while st.code() == Some(1618) && start.elapsed() < Duration::from_secs(600) {
            thread::sleep(Duration::from_secs(5));
            st = run()?;
        }
        st
    } else {
        Command::new(file).args(args).status()?
    };
    exit_ok(st.code().unwrap_or(-1))
}

pub fn unpack(file: &Path, dest: &Path) -> R<()> {
    fs::create_dir_all(dest)?;
    if is(file, "zip") {
        zip::ZipArchive::new(fs::File::open(file)?)?.extract_unwrapped_root_dir(dest, zip::read::root_dir_common_filter)?;
    } else if is(file, "7z") {
        sevenz_rust2::decompress_file(file, dest)?;
    } else {
        fs::copy(file, dest.join(file.file_name().ok_or("bad file name")?))?;
    }
    Ok(())
}

/// Holds `lock` open while `cmd` runs, then writes the exit code to `mark`.
fn user_script(cmd: &str, lock: &Path, mark: &Path) -> String {
    // the file is utf-8, cmd reads it in the oem codepage until chcp
    let esc = |s: &str| s.replace('%', "%%");
    let path = |p: &Path| esc(&p.display().to_string());
    format!("@echo off\r\nchcp 65001 >nul\r\n(\r\n{}\r\n) 9>\"{}\"\r\n>\"{}\" echo %errorlevel%\r\n", esc(cmd), path(lock), path(mark))
}

fn run_user(cmd: &str) -> R<()> {
    let dir = std::env::temp_dir().join("winkit");
    fs::create_dir_all(&dir)?;
    let id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let [bat, lock, mark] = ["cmd", "lock", "done"].map(|e| dir.join(format!("u{id}.{e}")));
    fs::write(&bat, user_script(cmd, &lock, &mark))?;
    Command::new(system("explorer.exe")).arg(&bat).status()?;
    let code = wait_user(&lock, &mark, Duration::from_secs(1200));
    let _ = (fs::remove_file(&bat), fs::remove_file(&mark));
    exit_ok(code?)
}

fn wait_user(lock: &Path, mark: &Path, limit: Duration) -> R<i32> {
    let code = || fs::read_to_string(mark).ok().and_then(|s| s.trim().parse().ok());
    let start = Instant::now();
    while start.elapsed() < limit {
        if let Some(c) = code() {
            return Ok(c);
        }
        // can only be deleted once the script and its installer are gone; the exit code comes right after
        if fs::remove_file(lock).is_ok() {
            thread::sleep(Duration::from_secs(3));
            return code().ok_or_else(|| "installer window was closed".into());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err("timed out waiting for installer".into())
}

pub fn spicetify(file: &Path) -> R<()> {
    let env = |k: &str| std::env::var(k).map(PathBuf::from).map_err(|_| format!("{k} not set"));
    let (roam, local) = (env("APPDATA")?, env("LOCALAPPDATA")?);
    let spotify = roam.join(r"Spotify\Spotify.exe");
    let start = Instant::now();
    while !spotify.exists() {
        if start.elapsed() > Duration::from_secs(120) {
            return Err("install Spotify first".into());
        }
        thread::sleep(Duration::from_secs(1));
    }
    let cli = local.join("spicetify");
    unpack(file, &cli)?;
    let mp = pick(&gh("spicetify/marketplace")?.1, "marketplace.zip").ok_or("marketplace.zip not found")?;
    let tmp = file.with_extension("mp");
    fs::create_dir_all(&tmp)?;
    unpack(&download(&mp, &tmp, &|_, _| {})?, &roam.join(r"spicetify\CustomApps\marketplace"))?;
    let prefs = roam.join(r"Spotify\prefs");
    if !prefs.exists() {
        run_user(&format!("start \"\" \"{}\"", spotify.display()))?;
        let start = Instant::now();
        while !prefs.exists() && start.elapsed() < Duration::from_secs(90) {
            thread::sleep(Duration::from_secs(1));
        }
    }
    let exe = cli.join("spicetify.exe");
    run_user(&format!(
        "\"{e}\" config custom_apps marketplace inject_css 1 replace_colors 1\r\n\"{e}\" backup apply",
        e = exe.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_matches() {
        assert!(glob("npp.*.installer.x64.exe", "npp.8.9.Installer.x64.exe"));
        assert!(!glob("npp.*.installer.x64.exe", "npp.8.9.Installer.x64.exe.sig"));
        assert!(glob("yt-dlp.exe", "YT-DLP.exe"));
        assert!(!glob("rufus-*p.exe", "rufus-4.16.exe"));
        assert!(glob("a*b*c", "axxbyyc"));
        assert!(!glob("ab*ba", "aba"));
        assert!(glob("*", "anything"));
    }

    #[test]
    fn pick_latest() {
        let f = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let cpuz = f(&["https://x.com/d/cpu-z_1.84-en.exe", "https://x.com/d/cpu-z_3.02-en.exe", "https://x.com/d/cpu-z_3.02-cn.exe"]);
        assert_eq!(pick(&cpuz, "cpu-z_*-en.exe").unwrap(), "https://x.com/d/cpu-z_3.02-en.exe");
        let ls = f(&["https://g/LocalSend-CLI-1.19.0-windows-x86-64.exe", "https://g/LocalSend-1.19.0-windows-x86-64.exe"]);
        assert_eq!(pick(&ls, "localsend-*-windows-x86-64.exe !cli").unwrap(), "https://g/LocalSend-1.19.0-windows-x86-64.exe");
        let hx = f(&["https://h/stable/2.0.2/HyperX.exe", "https://h/stable/3.2.0/HyperX.exe"]);
        assert_eq!(pick(&hx, "*/stable/*/hyperx.exe").unwrap(), "https://h/stable/3.2.0/HyperX.exe");
        assert_eq!(pick(&f(&["https://m/[G] a.zip"]), "*.zip").unwrap(), "https://m/%5BG%5D%20a.zip");
        assert_eq!(ver_of("https://x.com/files/foobar2000-x64_v2.26.3.exe").unwrap(), "2.26.3");
        assert_eq!(ver_of("https://veg.by/files/soundkeeper_v1.3.6.7z").unwrap(), "1.3.6");
        assert_eq!(ver_of("https://drivers.amd.com/d/26.20/amd-26.11.2-setup-261118_web.exe").unwrap(), "26.11.2");
    }

    #[test]
    fn versions() {
        for (s, v) in [("1.3.14.3042.gfdd7", "1.3.14.3042"), ("7.40.0.0   ", "7.40"), ("10.0", "10.0"), ("21.07", "21.07")] {
            assert_eq!(number(s).unwrap(), v);
        }
        assert!(number("0,0,0,0").is_none() && number("").is_none());
        // the same way as over the network, on an exe that is always here
        let exe = fs::read(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe").unwrap();
        let (start, rva) = resources(&exe[..4096]).unwrap();
        let (at, len) = version_block(&exe[start..]).unwrap();
        assert!(exe_version(&exe[start + at - rva..][..len]).unwrap().starts_with("10.0."));
        // damaged files give nothing and never panic
        for n in [0, 1, 64, 200, 300, 600] {
            assert!(resources(&exe[..n]).is_none() || n > 200);
            let _ = version_block(&exe[start..start + n]);
        }
    }

    #[test]
    fn signature_check() {
        let ps = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
        assert!(signed_by(ps, "Microsoft Windows").is_ok());
        assert!(signed_by(ps, "Wagnardsoft").is_err());
        let f = std::env::temp_dir().join("winkit_unsigned.exe");
        fs::write(&f, b"MZ").unwrap();
        assert!(signed_by(&f, "").is_err());
        fs::remove_file(f).unwrap();
    }

    #[test]
    fn every_app_has_desc() {
        let none: Vec<_> = APPS.iter().filter(|a| a.desc().is_empty()).map(|a| a.name).collect();
        assert!(none.is_empty(), "{none:?}");
    }

    #[test]
    fn ext_merge_keeps_others() {
        let (s, _) = ext_merge(Some(r#"{"x":{"installation_mode":"blocked"}}"#), "abc", Some(chromium())).unwrap();
        assert!(s.contains(r#""x""#) && s.contains("normal_installed"));
        assert_eq!(ext_merge(Some(&s), "abc", None).unwrap(), (r#"{"x":{"installation_mode":"blocked"}}"#.to_string(), true));
        assert_eq!(ext_merge(Some(r#"{"x":{}}"#), "abc", None).unwrap().1, false);
        assert_eq!(ext_merge(None, "abc", None).unwrap(), ("{}".to_string(), false));
        assert!(ext_merge(Some("garbage"), "abc", Some(chromium())).is_err());
        assert!(ext_merge(None, "abc", Some(chromium())).unwrap().0.contains("abc"));
        assert!(ext_merge(None, "a@b", Some(amo("x"))).unwrap().0.contains("downloads/latest/x/latest.xpi"));
    }

    #[test]
    fn user_script_writes_exit_code() {
        let dir = std::env::temp_dir().join("winkit-тест 50%");
        fs::create_dir_all(&dir).unwrap();
        for (cmd, want) in [("ver >nul", "0"), ("cmd /c exit 7", "7")] {
            let [bat, lock, mark] = ["t.cmd", "t.lock", "t.done"].map(|f| dir.join(f));
            fs::write(&bat, user_script(cmd, &lock, &mark)).unwrap();
            Command::new("cmd").arg("/c").arg(&bat).status().unwrap();
            assert_eq!(fs::read_to_string(&mark).unwrap().trim(), want);
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn closed_window_is_noticed() {
        let dir = std::env::temp_dir().join("winkit-closed");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let wait = |name: &str, cmd: &str, kill: bool| {
            let [bat, lock, mark] = ["cmd", "lock", "done"].map(|e| dir.join(format!("{name}.{e}")));
            fs::write(&bat, user_script(cmd, &lock, &mark)).unwrap();
            let mut run = Command::new("cmd").arg("/c").arg(&bat).spawn().unwrap();
            if kill {
                thread::sleep(Duration::from_secs(1));
                run.kill().unwrap();
            }
            let r = wait_user(&lock, &mark, Duration::from_secs(20));
            let _ = run.wait();
            r
        };
        let slow = "ping -n 4 127.0.0.1 >nul";
        assert_eq!(wait("ok", &format!("{slow}\r\ncmd /c exit 7"), false).unwrap(), 7);
        assert_eq!(wait("closed", slow, true).unwrap_err().to_string(), "installer window was closed");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn links_resolve() {
        let html = r#"<a href="files/a.zip"> <a href='/b.exe'> <a href="https://x.org/c.msi"> <a href="//y.org/d.exe"> <a href=https://z.org/f.exe class=x> <link>https://s.net/e/download</link>"#;
        assert_eq!(
            links(html, "https://site.com/dl/page"),
            ["https://site.com/dl/files/a.zip", "https://site.com/b.exe", "https://x.org/c.msi", "https://y.org/d.exe", "https://z.org/f.exe", "https://s.net/e/download"]
        );
    }

    #[test]
    fn installed_names() {
        let is = |app: &str, entry: &str| APPS.iter().find(|a| a.name == app).unwrap().is(entry);
        for (app, entry) in [
            ("7-Zip", "7-Zip 26.06 (x64)"),
            ("LocalSend", "LocalSend version 1.19.0"),
            ("Notepad++", "Notepad++ (64-bit x64)"),
            ("Firefox", "Mozilla Firefox (x64 ru)"),
            ("WizTree", "WizTree v4.35"),
            ("Antigravity", "Antigravity 2.42.0"),
            ("PowerToys", "PowerToys (Preview) x64"),
            ("Krita", "Krita (x64) 5.3.5"),
            ("TeamSpeak", "TeamSpeak"),
            ("Roblox", "Roblox Player for user"),
            ("VC++ Redist", "Microsoft Visual C++ v14 Redistributable (x64) - 14.52.37025"),
            (".NET Desktop 10", "Microsoft Windows Desktop Runtime - 10.0.15 (x64)"),
            ("ChatGPT", "OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0"),
        ] {
            assert!(is(app, entry), "{app}");
        }
        for (app, entry) in [
            ("Git", "GitHub Desktop"),
            ("Antigravity", "Antigravity IDE 2.10.0"),
            ("NVIDIA App", "NVIDIA App driver settings"),
            (".NET Desktop 8", "Microsoft Windows Desktop Runtime - 10.0.15 (x64)"),
            ("Python", "Python Launcher"),
            ("Git", "GitHub CLI"),
            ("TeamSpeak", "TeamSpeak 3 Client"),
            ("Roblox", "Roblox Studio for user"),
            ("VC++ Redist", "Microsoft Visual C++ v14 Redistributable (x86) - 14.52.37025"),
        ] {
            assert!(!is(app, entry), "{app}");
        }
    }

    #[test]
    fn installed_portable() {
        let dir = std::env::temp_dir().join("winkit-portable");
        fs::create_dir_all(dir.join("Rufus")).unwrap();
        let rufus = || installed(&dir)[APPS.iter().position(|a| a.name == "Rufus").unwrap()];
        assert!(!rufus());
        fs::write(dir.join(r"Rufus\rufus.exe"), "").unwrap();
        assert!(rufus());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn update_swaps_file() {
        assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let dir = std::env::temp_dir().join("winkit-swap");
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("WinKit.exe");
        fs::write(&exe, "old").unwrap();
        for new in ["one", "two"] {
            swap(&exe, new.as_bytes()).unwrap();
            assert_eq!(fs::read_to_string(&exe).unwrap(), new);
        }
        assert_eq!(fs::read_to_string(dir.join("WinKit.exe.old")).unwrap(), "one");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    #[ignore]
    fn release_checksum() {
        let dir = std::env::temp_dir().join("winkit-checksum");
        fs::create_dir_all(&dir).unwrap();
        let u = asset("Vencord/Installer", "VencordInstallerCli.exe").unwrap();
        let file = download(&u.url, &dir, &|_, _| {}).unwrap();
        assert_eq!(sha256(&fs::read(file).unwrap()).unwrap(), u.sha);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A link can work and still lead to a version nobody updates anymore. winget may lag behind too, so only being older than winget counts.
    #[test]
    #[ignore]
    fn not_behind_winget() {
        let ids = [
            ("Google Chrome", "Google.Chrome"),
            ("Discord", "Discord.Discord"),
            ("VC++ Redist", "Microsoft.VCRedist.2015+.x64"),
            ("VC++ Redist x86", "Microsoft.VCRedist.2015+.x86"),
            ("Audacity", "Audacity.Audacity"),
            ("GIMP", "GIMP.GIMP.3"),
            ("Krita", "KDE.Krita"),
            ("Vivaldi", "Vivaldi.Vivaldi"),
            ("Tor Browser", "TorProject.TorBrowser"),
            ("SumatraPDF", "SumatraPDF.SumatraPDF"),
            ("GitHub CLI", "GitHub.cli"),
            ("WizTree", "AntibodySoftware.WizTree"),
            ("Bitwarden", "Bitwarden.Bitwarden"),
            ("LatencyMon", "Resplendence.LatencyMon"),
            ("Steam", "Valve.Steam"),
            ("Process Lasso", "BitSum.ProcessLasso"),
            ("HWiNFO", "REALiX.HWiNFO"),
            ("VS Code", "Microsoft.VisualStudioCode"),
            ("Firefox", "Mozilla.Firefox"),
            ("Helium", "ImputNet.Helium"),
            ("Telegram", "Telegram.TelegramDesktop"),
            ("LocalSend", "LocalSend.LocalSend"),
            ("VLC", "VideoLAN.VLC"),
            ("foobar2000", "PeterPawlowski.foobar2000"),
            ("OBS Studio", "OBSProject.OBSStudio"),
            ("ShareX", "ShareX.ShareX"),
            ("HandBrake", "HandBrake.HandBrake"),
            ("ImageGlass", "DuongDieuPhap.ImageGlass"),
            ("qBittorrent", "qBittorrent.qBittorrent"),
            ("7-Zip", "7zip.7zip"),
            ("Everything", "voidtools.Everything"),
            ("Notepad++", "Notepad++.Notepad++"),
            ("AutoHotkey", "AutoHotkey.AutoHotkey"),
            ("PowerToys", "Microsoft.PowerToys"),
            ("Obsidian", "Obsidian.Obsidian"),
            ("Git", "Git.Git"),
            ("DDU", "Wagnardsoft.DisplayDriverUninstaller"),
            ("CPU-Z", "CPUID.CPU-Z"),
            ("HWMonitor", "CPUID.HWMonitor"),
            ("Prism Launcher", "PrismLauncher.PrismLauncher"),
            ("Modrinth App", "Modrinth.ModrinthApp"),
            ("Lunar Client", "Moonsworth.LunarClient"),
            ("BCUninstaller", "Klocman.BulkCrapUninstaller"),
            ("CrystalDiskInfo", "CrystalDewWorld.CrystalDiskInfo"),
            ("TranslucentTB", "CharlesMilette.TranslucentTB"),
            ("Happ", "Happ.Happ"),
            ("AmneziaVPN", "AmneziaVPN.AmneziaVPN"),
            ("Node.js", "OpenJS.NodeJS.LTS"),
            ("Antigravity", "Google.Antigravity"),
            ("Antigravity IDE", "Google.AntigravityIDE"),
        ];
        let bad = std::sync::Mutex::new(vec![]);
        every_app(|a| {
            let Some((_, id)) = ids.iter().find(|i| i.0 == a.name) else { return };
            let ours = resolve(a).map(|mut r| {
                if r.ver.is_empty() {
                    r.ver = version(a, &r).unwrap_or_default();
                }
                r
            });
            match (ours, winget(id)) {
                (Ok(r), Ok((theirs, _))) if nums(&r.ver).iter().take(2).lt(nums(&theirs).iter().take(2)) => bad.lock().unwrap().push(format!("{}: {} here, {theirs} in winget", a.name, r.ver)),
                (Ok(r), Ok((theirs, _))) => println!("{:<18} {:<16} {theirs}", a.name, r.ver),
                (r, w) => bad.lock().unwrap().push(format!("{}: {:?} {:?}", a.name, r.err(), w.err())),
            }
        });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    fn every_app(f: impl Fn(&App) + Sync) {
        thread::scope(|s| APPS.iter().for_each(|a| drop(s.spawn(|| f(a)))));
    }

    #[test]
    fn links_in_json() {
        assert_eq!(links(r#"{"binary" : "https://a.org/b.exe", "version" : "1.0"}"#, "https://a.org/x.json"), ["https://a.org/b.exe"]);
    }

    #[test]
    #[ignore]
    fn catalog_resolves() {
        let bad = std::sync::Mutex::new(vec![]);
        // all at once, the way the app does it on start
        every_app(|a| {
            let mut bad_here = vec![];
            match resolve(a) {
                Ok(r) if (a.inst.is_empty() || r.inst.is_some()) && (a.port.is_empty() || r.port.is_some()) => {
                    let ver = if r.ver.is_empty() { version(a, &r).unwrap_or_default() } else { r.ver.clone() };
                    if ver.is_empty() {
                        bad_here.push(format!("{}: no version", a.name));
                    }
                    for u in r.inst.iter().chain(&r.port) {
                        match a.src {
                            Src::Url => {
                                if let Err(e) = AGENT.head(u).call() {
                                    bad_here.push(format!("{}: {e}", a.name));
                                }
                            }
                            Src::Ext(id) => {
                                let page = get(&format!("https://chromewebstore.google.com/detail/{id}")).unwrap_or_default();
                                if page.contains("<title>Chrome Web Store</title>") || !page.contains("<title>") {
                                    bad_here.push(format!("{}: not in store", a.name));
                                }
                                if let Some((slug, guid)) = a.gecko() {
                                    let amo = get(&format!("https://addons.mozilla.org/api/v5/addons/addon/{slug}/")).unwrap_or_default();
                                    if !amo.contains(&format!("\"guid\":\"{guid}\"")) {
                                        bad_here.push(format!("{}: amo guid mismatch", a.name));
                                    }
                                }
                            }
                            _ => {}
                        }
                        println!("{:<18} {:<16} {}", a.name, ver, u);
                    }
                }
                r => bad_here.push(format!("{}: {:?}", a.name, r)),
            }
            bad.lock().unwrap().extend(bad_here);
        });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn system_paths() {
        for p in [r"System32\WindowsPowerShell\v1.0\powershell.exe", r"System32\msiexec.exe", "explorer.exe"] {
            assert!(system(p).is_absolute() && system(p).exists(), "{p}");
        }
        assert!(program_files().unwrap().is_dir());
    }

    #[test]
    fn site_of() {
        assert_eq!(site("https://us.download.nvidia.com/a/b.exe"), site("https://www.nvidia.com/en-us/"));
        assert_ne!(site("https://nvidia.com.evil.org/b.exe"), site("https://www.nvidia.com/"));
    }

    /// Downloads the whole catalog (about 7 GB) or only the programs listed in WINKIT_ONLY, checks signatures and unpacks portables. Installs nothing.
    #[test]
    #[ignore]
    fn downloads_verify() {
        let root = std::env::temp_dir().join("winkit-verify");
        let only = std::env::var("WINKIT_ONLY").unwrap_or_default();
        let jobs: Vec<(&App, bool)> = APPS.iter().filter(|a| !matches!(a.src, Src::Ext(_)) && (only.is_empty() || only.split(',').any(|n| n == a.name))).flat_map(|a| [(a, false), (a, true)]).filter(|(a, p)| !(if *p { a.port } else { a.inst }).is_empty()).collect();
        let (next, bad) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
        let one = |i: usize, app: &App, port: bool| -> R<String> {
            let dir = root.join(i.to_string());
            fs::create_dir_all(&dir)?;
            let rel = resolve(app)?;
            let file = download(&if port { rel.port } else { rel.inst }.ok_or("no file")?, &dir, &|_, _| {})?;
            if port {
                portable(&file, &dir.join("out"), app.signer)?;
                return Ok(format!("{} files", fs::read_dir(dir.join("out"))?.count()));
            }
            let exe = checked(&file, app.signer)?;
            Ok(if app.signer.is_empty() { format!("not pinned, {}", signed_by(&exe, "").unwrap_err()) } else { "signature ok".into() })
        };
        thread::scope(|s| {
            for _ in 0..6 {
                s.spawn(|| {
                    while let Some((i, &(app, port))) = Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).and_then(|i| Some((i, jobs.get(i)?))) {
                        let mode = if port { "port" } else { "inst" };
                        match one(i, app, port) {
                            Ok(s) => println!("{:<18} {mode} {s}", app.name),
                            Err(e) => bad.lock().unwrap().push(format!("{} {mode}: {e}", app.name)),
                        }
                        let _ = fs::remove_dir_all(root.join(i.to_string()));
                    }
                });
            }
        });
        let _ = fs::remove_dir_all(&root);
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    #[ignore]
    fn downloads_start() {
        let bad = std::sync::Mutex::new(vec![]);
        every_app(|a| {
            let errs: Vec<String> = match resolve(a) {
                // a site that may refuse programs says nothing about the link
                _ if matches!(a.src, Src::Ext(_)) || a.manual().is_some() => vec![],
                Ok(r) => r.inst.into_iter().chain(r.port).filter_map(|u| open(&u).err().map(|e| format!("{}: {u}: {e}", a.name))).collect(),
                Err(e) => vec![format!("{}: {e}", a.name)],
            };
            bad.lock().unwrap().extend(errs);
        });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
