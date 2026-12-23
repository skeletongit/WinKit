#![windows_subsystem = "windows"]

mod icon;

use winkit::{catalog, core};

use catalog::{APPS, Src};
use eframe::egui::*;
use std::{
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const BG: Color32 = Color32::from_rgb(12, 12, 12);
const ROW: Color32 = Color32::from_rgb(24, 24, 24);
const LINE: Color32 = Color32::from_rgb(38, 38, 38);
const FG: Color32 = Color32::from_rgb(204, 204, 204);
const HI: Color32 = Color32::from_rgb(242, 242, 242);
const DIM: Color32 = Color32::from_rgb(110, 110, 110);
const OK: Color32 = Color32::from_rgb(22, 198, 12);
const WARN: Color32 = Color32::from_rgb(193, 156, 0);
const ERR: Color32 = Color32::from_rgb(231, 72, 86);

#[derive(Clone, Default)]
enum St {
    #[default]
    Idle,
    Busy(String),
    Done,
    Fail(String),
}

#[derive(Default)]
struct Row {
    rel: Option<Result<core::Rel, String>>,
    st: St,
}

#[derive(Default)]
struct Shared {
    rows: Vec<Row>,
    log: Vec<(String, Color32)>,
    busy: bool,
    /// Current job and how many there are, 0 of 0 while winkit updates itself.
    step: (usize, usize),
    /// Bytes per second, 0 when nothing is downloading.
    speed: u64,
    /// Rows that have just succeeded and should be unticked.
    fresh: Vec<usize>,
    have: Vec<bool>,
    update: Option<core::Update>,
    /// Version of uBlock Origin, which Firefox gets instead of Ghostery.
    ublock: Option<String>,
}

impl Shared {
    fn progress(&self) -> String {
        let step = match self.step {
            (_, 0) => "updating".to_string(),
            (i, n) => format!("{i}/{n}"),
        };
        if self.speed > 0 { format!("{step}  {:.1} MB/s", self.speed as f64 / 1048576.0) } else { step }
    }
}

type Sh = Arc<Mutex<Shared>>;

struct Gui {
    sh: Sh,
    sel: Vec<bool>,
    port: Vec<bool>,
    q: String,
    cat: &'static str,
    dir: String,
    br: [bool; 4],
    /// The user tried to close the window during an installation.
    leave: bool,
    quit: bool,
}

/// Pauses in seconds before each lookup: GitHub refuses for a while when asked too often.
const RETRY: [u64; 3] = [0, 20, 60];

const BROWSERS: [&str; 4] = ["chrome", "brave", "helium", "firefox"];

fn shown(i: usize, [c, b, h, f]: [bool; 4]) -> (&'static str, bool, String) {
    if APPS[i].name != "Ghostery" {
        let off = APPS[i].cat == "ext" && APPS[i].gecko().is_none() && f && !c && !b && !h;
        return (APPS[i].name, off, String::new());
    }
    let note = [(b, "brave can enable ublock itself"), (f && (c || b), "firefox gets ublock origin")].iter().filter(|n| n.0).map(|n| n.1).collect::<Vec<_>>().join(", ");
    let off = h && !c && !b && !f;
    (if f && !c && !b { "uBlock Origin" } else { "Ghostery" }, off, note)
}

fn detect() -> [bool; 4] {
    let roots = ["LOCALAPPDATA", "ProgramFiles", "ProgramFiles(x86)"].map(std::env::var_os);
    [r"Google\Chrome\Application\chrome.exe", r"BraveSoftware\Brave-Browser\Application\brave.exe", r"imput\Helium\Application\chrome.exe", r"Mozilla Firefox\firefox.exe"]
        .map(|r| roots.iter().flatten().any(|d| Path::new(d).join(r).exists()))
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_title("WinKit").with_inner_size([980.0, 660.0]).with_min_inner_size([780.0, 420.0]).with_icon(IconData { rgba: icon::rgba(64), width: 64, height: 64 }),
        ..Default::default()
    };
    eframe::run_native("WinKit", opts, Box::new(|cc| Ok(Box::new(Gui::new(&cc.egui_ctx)))))
}

fn style(ctx: &Context) {
    let mut f = FontDefinitions::default();
    if let Ok(b) = std::fs::read(r"C:\Windows\Fonts\consola.ttf") {
        f.font_data.insert("consolas".into(), Arc::new(FontData::from_owned(b)));
        for fam in [FontFamily::Monospace, FontFamily::Proportional] {
            f.families.entry(fam).or_default().insert(0, "consolas".into());
        }
    }
    ctx.set_fonts(f);
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|s| {
        for id in s.text_styles.values_mut() {
            *id = FontId::monospace(14.0);
        }
        s.spacing.item_spacing = vec2(10.0, 5.0);
        s.interaction.tooltip_delay = 1.0;
        s.visuals.window_stroke = Stroke::new(1.0, LINE);
        s.visuals.window_corner_radius = CornerRadius::ZERO;
        s.visuals.menu_corner_radius = CornerRadius::ZERO;
        s.visuals.popup_shadow = Default::default();
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = BG;
        v.extreme_bg_color = BG;
        v.selection.bg_fill = Color32::from_rgb(50, 50, 50);
        v.selection.stroke = Stroke::new(1.0, HI);
        v.text_cursor.stroke = Stroke::new(2.0, FG);
        let w = &mut v.widgets;
        for w in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            w.corner_radius = CornerRadius::ZERO;
            w.fg_stroke.color = FG;
            w.expansion = 0.0;
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    });
}

impl Gui {
    fn new(ctx: &Context) -> Self {
        style(ctx);
        let dir = r"C:\Portable";
        let sh: Sh = Arc::new(Mutex::new(Shared { rows: APPS.iter().map(|_| Row::default()).collect(), have: core::installed(Path::new(dir)), ..Default::default() }));
        {
            let (sh, ctx) = (sh.clone(), ctx.clone());
            thread::spawn(move || {
                core::cleanup();
                for wait in RETRY {
                    thread::sleep(Duration::from_secs(wait));
                    if let Ok(u) = core::newer() {
                        sh.lock().unwrap().update = u;
                        ctx.request_repaint();
                        break;
                    }
                }
            });
        }
        for i in 0..APPS.len() {
            let (sh, ctx) = (sh.clone(), ctx.clone());
            thread::spawn(move || {
                for (n, wait) in RETRY.into_iter().enumerate() {
                    thread::sleep(Duration::from_secs(wait));
                    let done = look_up(&sh, i, n + 1 == RETRY.len());
                    ctx.request_repaint();
                    if done {
                        break;
                    }
                }
            });
        }
        Self {
            sh,
            sel: vec![false; APPS.len()],
            port: APPS.iter().map(|a| a.inst.is_empty()).collect(),
            q: String::new(),
            cat: "all",
            dir: dir.into(),
            br: detect(),
            leave: false,
            quit: false,
        }
    }

    fn start(&mut self, ctx: Context, del: bool) {
        let jobs: Vec<(usize, bool)> = {
            let mut s = self.sh.lock().unwrap();
            s.busy = true;
            let picked = (0..APPS.len()).filter(|&i| self.sel[i] && (!del || APPS[i].cat == "ext"));
            let jobs: Vec<_> = picked.map(|i| (i, del || portable(&s.rows[i], self.port[i]))).collect();
            for &(i, _) in &jobs {
                s.rows[i].st = St::Busy("queued".into());
            }
            s.step = (0, jobs.len());
            jobs
        };
        let (sh, dir, br) = (self.sh.clone(), PathBuf::from(self.dir.trim()), self.br);
        thread::spawn(move || {
            let stage = core::stage().map_err(|e| format!("temp folder: {e}"));
            let total = jobs.len();
            for (k, (i, port)) in jobs.into_iter().enumerate() {
                sh.lock().unwrap().step = (k + 1, total);
                let r = stage.clone().map_err(Into::into).and_then(|d| {
                    let tmp = d.join(i.to_string());
                    let r = catch_unwind(AssertUnwindSafe(|| job(&sh, &ctx, i, port, &dir, &tmp, br))).unwrap_or_else(|_| Err("internal error".into()));
                    let _ = std::fs::remove_dir_all(&tmp);
                    r
                });
                let have = core::installed(&dir);
                let mut s = sh.lock().unwrap();
                s.have = have;
                if r.is_ok() {
                    s.fresh.push(i);
                }
                let name = shown(i, br).0;
                let (st, line) = match r {
                    Ok(()) if matches!(APPS[i].src, Src::Ext(_)) => (St::Done, (format!("{name}: {}", if port { "removed (restart browser)" } else if br[2] && APPS[i].name != "Ghostery" { "added, restart helium and enable it in chrome://extensions" } else { "added (restart browser)" }), DIM)),
                    Ok(()) if port => (St::Done, (format!("{name}: unpacked to {}", dir.join(APPS[i].folder()).display()), DIM)),
                    Ok(()) => (St::Done, (format!("{name}: installed"), DIM)),
                    Err(e) => (St::Fail(e.to_string()), (format!("{name}: {e}"), ERR)),
                };
                s.rows[i].st = st;
                s.log.push(line);
                ctx.request_repaint();
            }
            if let Ok(d) = &stage {
                core::unstage(d);
            }
            sh.lock().unwrap().busy = false;
            ctx.request_repaint();
        });
    }

    fn update(&self, ctx: Context, u: core::Update) {
        {
            let mut s = self.sh.lock().unwrap();
            s.busy = true;
            s.step = (0, 0);
        }
        let sh = self.sh.clone();
        thread::spawn(move || {
            let meter = meter(&sh, &ctx);
            let r = catch_unwind(AssertUnwindSafe(|| core::update(&u, &|d, _| meter(d)))).unwrap_or_else(|_| Err("internal error".into()));
            if r.is_ok() {
                // the new version is already starting
                std::process::exit(0);
            }
            let mut s = sh.lock().unwrap();
            s.log.extend(r.err().map(|e| (format!("update: {e}"), ERR)));
            s.speed = 0;
            s.busy = false;
            ctx.request_repaint();
        });
    }
}

/// Fills in the links and the version of a row. Shows a failure only on the last try.
fn look_up(sh: &Sh, i: usize, last: bool) -> bool {
    let known = sh.lock().unwrap().rows[i].rel.clone();
    let rel = match known {
        Some(Ok(r)) => r,
        _ => match core::resolve(&APPS[i]) {
            Ok(r) => r,
            Err(e) if last => {
                sh.lock().unwrap().rows[i].rel = Some(Err(e.to_string()));
                return true;
            }
            Err(_) => return false,
        },
    };
    // can be installed already, the version may come later
    sh.lock().unwrap().rows[i].rel = Some(Ok(rel.clone()));
    if APPS[i].name == "Ghostery" && let Some((slug, _)) = APPS[i].gecko() {
        let ver = core::amo_version(slug);
        sh.lock().unwrap().ublock = ver;
    }
    if !rel.ver.is_empty() {
        return true;
    }
    let ver = core::version(&APPS[i], &rel).or(last.then(|| "?".into()));
    if let (Some(v), Some(Ok(r))) = (&ver, &mut sh.lock().unwrap().rows[i].rel) {
        r.ver = v.clone();
    }
    ver.is_some()
}

/// Turns the number of bytes downloaded so far into speed, twice a second.
fn meter(sh: &Sh, ctx: &Context) -> impl Fn(u64) {
    let last = Cell::new((Instant::now(), 0));
    move |done| {
        let (at, was) = last.get();
        let dt = at.elapsed();
        if dt >= Duration::from_millis(500) {
            last.set((Instant::now(), done));
            sh.lock().unwrap().speed = ((done - was) as f64 / dt.as_secs_f64()) as u64;
            ctx.request_repaint();
        }
    }
}

/// The mode the row shows: when the release has only one kind of file, that one.
fn portable(row: &Row, want: bool) -> bool {
    match &row.rel {
        Some(Ok(r)) if r.inst.is_none() || r.port.is_none() => r.port.is_some(),
        _ => want,
    }
}

fn job(sh: &Sh, ctx: &Context, i: usize, port: bool, dir: &Path, tmp: &Path, br: [bool; 4]) -> core::R<()> {
    let set = |s: String| {
        sh.lock().unwrap().rows[i].st = St::Busy(s);
        ctx.request_repaint();
    };
    if let Src::Ext(id) = APPS[i].src {
        let mut br = br;
        br[2] &= APPS[i].name != "Ghostery";
        return core::set_ext(id, APPS[i].gecko(), br, !port);
    }
    if port && !dir.is_absolute() {
        return Err("portable dir must be a full path like C:\\Portable".into());
    }
    let cached = sh.lock().unwrap().rows[i].rel.clone();
    std::fs::create_dir_all(tmp)?;
    let fetch = |rel: core::Rel| {
        let url = if port { rel.port } else { rel.inst }.ok_or("no file for this mode")?;
        let (last, meter) = (Cell::new(u64::MAX), meter(sh, ctx));
        let file = core::download(&url, tmp, &|d, t| {
            meter(d);
            let p = if t > 0 { d * 100 / t } else { d >> 20 };
            if p != last.replace(p) {
                set(if t > 0 { format!("{p}%") } else { format!("{p} MB") });
            }
        });
        sh.lock().unwrap().speed = 0;
        file
    };
    let fresh = || {
        set("resolve".into());
        let mut rel = core::resolve(&APPS[i])?;
        {
            let mut s = sh.lock().unwrap();
            if rel.ver.is_empty() {
                rel.ver = match &s.rows[i].rel {
                    Some(Ok(old)) => old.ver.clone(),
                    Some(Err(_)) => "?".into(),
                    None => String::new(), // still being looked up
                };
            }
            s.rows[i].rel = Some(Ok(rel.clone()));
        }
        fetch(rel)
    };
    // a link found at startup may have expired since
    let file = match cached {
        Some(Ok(r)) if !matches!(APPS[i].src, Src::Tpu(_)) => fetch(r).or_else(|_| fresh()),
        _ => fresh().or_else(|_| fresh()),
    };
    if let (Err(_), Some(page)) = (&file, APPS[i].manual()) {
        core::open_page(page)?;
        return Err("the site refused, download it on the page that has just opened".into());
    }
    let file = file?;
    set(if port { "unpack" } else { "install" }.into());
    let a = &APPS[i];
    match a.hook {
        Some(h) => h(&file),
        None if port => core::portable(&file, &dir.join(a.folder()), a.signer),
        None => core::install(&file, a.args, a.user, a.signer),
    }
}

fn cell(ui: &mut Ui, w: f32, t: RichText) -> Response {
    ui.allocate_ui_with_layout(vec2(w, 20.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(w);
        ui.add(Label::new(t).sense(Sense::click()).truncate().selectable(false))
    })
    .inner
}

fn link(ui: &mut Ui, t: &str, c: Color32) -> bool {
    ui.add(Label::new(RichText::new(t).color(c)).sense(Sense::click()).selectable(false)).on_hover_cursor(CursorIcon::PointingHand).clicked()
}

const COLS: [f32; 6] = [34.0, 190.0, 80.0, 150.0, 110.0, 90.0];

impl eframe::App for Gui {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let sh = self.sh.clone();
        let mut s = sh.lock().unwrap();
        for i in std::mem::take(&mut s.fresh) {
            self.sel[i] = false;
        }
        if s.busy && !self.quit && ui.input(|i| i.viewport().close_requested()) {
            ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
            self.leave = true;
        }
        self.leave &= s.busy;
        let pad = Frame::new().fill(BG).inner_margin(Margin::symmetric(18, 12));
        let q = self.q.to_lowercase();
        let mut vis: Vec<usize> = (0..APPS.len())
            .filter(|&i| (APPS[i].cat == self.cat || self.cat == "all" && APPS[i].cat != "ext") && !shown(i, self.br).1 && (APPS[i].name.to_lowercase().contains(&q) || APPS[i].desc().to_lowercase().contains(&q)))
            .collect();
        let br = self.br;
        vis.sort_by_key(|&i| {
            let addon = APPS[i].name.starts_with('└');
            (shown(if addon { i - 1 } else { i }, br).0.to_lowercase(), addon)
        });
        let off: Vec<bool> = (0..APPS.len()).map(|i| shown(i, br).1).collect();
        for i in 0..APPS.len() {
            self.sel[i] &= !off[i];
        }
        let n = self.sel.iter().filter(|x| **x).count();
        let (mut go, mut up) = (None, None);

        Panel::top("top").frame(pad).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("winkit").color(HI));
                ui.label(RichText::new(format!("{} apps", APPS.iter().filter(|a| a.cat != "ext").count())).color(DIM));
                if let Some(u) = &s.update {
                    ui.label(RichText::new(format!("{} available", u.ver)).color(WARN));
                    if !s.busy && link(ui, "[ update ]", OK) {
                        up = Some(u.clone());
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(">").color(OK));
                ui.add(TextEdit::singleline(&mut self.q).frame(Frame::NONE).hint_text("search").desired_width(200.0));
                let mut cats = vec!["all"];
                for a in APPS {
                    if !cats.contains(&a.cat) {
                        cats.push(a.cat);
                    }
                }
                for c in cats {
                    if link(ui, c, if self.cat == c { HI } else { DIM }) {
                        if c == "ext" && self.cat != c {
                            self.br = detect();
                        }
                        self.cat = c;
                    }
                }
            });
        });

        Panel::bottom("bot").frame(pad).show(ui, |ui| {
            let tail = &s.log[s.log.len().saturating_sub(4)..];
            for k in 0..4 {
                let (t, c) = tail.get(k).cloned().unwrap_or_default();
                ui.label(RichText::new(t).color(c));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if self.cat == "ext" {
                    ui.label(RichText::new("browser").color(DIM));
                    for (b, on) in BROWSERS.iter().zip(&mut self.br) {
                        if link(ui, &format!("{} {b}", if *on { "[x]" } else { "[ ]" }), if *on { OK } else { DIM }) {
                            *on = !*on;
                        }
                    }
                } else {
                    ui.label(RichText::new("portable dir").color(DIM));
                    if ui.add(TextEdit::singleline(&mut self.dir).frame(Frame::NONE).desired_width(260.0)).changed() {
                        s.have = core::installed(Path::new(self.dir.trim()));
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if s.busy {
                        ui.label(RichText::new(s.progress()).color(WARN));
                    } else {
                        if link(ui, &format!("[ install {n} ]"), if n > 0 { OK } else { DIM }) && n > 0 {
                            go = Some(false);
                        }
                        let d = (0..APPS.len()).filter(|&i| self.sel[i] && APPS[i].cat == "ext").count();
                        if self.cat == "ext" && !self.br[3] && link(ui, &format!("[ delete {d} ]"), if d > 0 { ERR } else { DIM }) && d > 0 {
                            go = Some(true);
                        }
                    }
                    if n > 0 && link(ui, "clear", DIM) {
                        self.sel.fill(false);
                    }
                });
            });
        });

        CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(18, 0))).show(ui, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let all = vis.iter().any(|&i| !off[i]) && vis.iter().all(|&i| self.sel[i] || off[i]);
                let bg = ui.painter().add(Shape::Noop);
                let a = cell(ui, COLS[0], RichText::new(if all { "[x]" } else { "[ ]" }).color(if all { OK } else { DIM }));
                let b = cell(ui, COLS[1], RichText::new("select all").color(DIM));
                if a.hovered() || b.hovered() {
                    let r = a.rect.union(b.rect).expand2(vec2(8.0, 2.5)).translate(vec2(0.0, -2.0));
                    ui.painter().with_clip_rect(r).set(bg, Shape::rect_filled(r, 0.0, ROW));
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if a.clicked() || b.clicked() {
                    vis.iter().for_each(|&i| self.sel[i] = !all && !off[i]);
                }
                for (w, h) in COLS[2..].iter().zip(["type", "version", "mode", "status"]) {
                    cell(ui, *w, RichText::new(h).color(DIM));
                }
            });
            ui.separator();
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for &i in &vis {
                    let (a, row, on) = (&APPS[i], &s.rows[i], self.sel[i]);
                    let (name, dis, note) = shown(i, br);
                    let bg = ui.painter().add(Shape::Noop);
                    let r = ui.horizontal(|ui| {
                        let mut hit = cell(ui, COLS[0], RichText::new(if on { "[x]" } else { "[ ]" }).color(if on { OK } else if dis { LINE } else { DIM })).clicked();
                        hit |= cell(ui, COLS[1], RichText::new(name).color(if on { HI } else if dis { DIM } else { FG })).clicked();
                        hit |= cell(ui, COLS[2], RichText::new(a.cat).color(DIM)).clicked();
                        let (ver, vc) = match &row.rel {
                            Some(Ok(_)) if name != a.name => (s.ublock.clone().unwrap_or("?".into()), DIM),
                            Some(Ok(r)) if !r.ver.is_empty() => (r.ver.clone(), DIM),
                            None | Some(Ok(_)) => ("...".to_string(), DIM),
                            Some(Err(_)) => ("unavailable".to_string(), ERR),
                        };
                        let v = cell(ui, COLS[3], RichText::new(ver).color(vc));
                        if let Some(Err(e)) = &row.rel {
                            v.clone().on_hover_text(e);
                        }
                        hit |= v.clicked();
                        let (hi, hp) = match &row.rel {
                            Some(Ok(r)) => (r.inst.is_some(), r.port.is_some()),
                            _ => (!a.inst.is_empty(), !a.port.is_empty()),
                        };
                        ui.allocate_ui_with_layout(vec2(COLS[4], 20.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_width(COLS[4]);
                            let p = self.port[i];
                            if hi && link(ui, "inst", if !p || !hp { FG } else { DIM }) {
                                self.port[i] = false;
                            }
                            if hp && link(ui, "port", if p || !hi { FG } else { DIM }) {
                                self.port[i] = true;
                            }
                        });
                        let (t, c) = match &row.st {
                            St::Idle if s.have[i] => ("installed".into(), DIM),
                            St::Idle => (String::new(), DIM),
                            St::Busy(t) => (t.clone(), WARN),
                            St::Done => ("done".into(), OK),
                            St::Fail(_) => ("fail".into(), ERR),
                        };
                        if t.is_empty() && !note.is_empty() {
                            ui.add(Label::new(RichText::new(note).color(DIM)).truncate().selectable(false));
                        } else {
                            let st = cell(ui, COLS[5], RichText::new(t).color(c));
                            if let St::Fail(e) = &row.st {
                                st.on_hover_text(e);
                            }
                        }
                        hit
                    });
                    if r.inner && !dis {
                        self.sel[i] = !on;
                    }
                    let rr = r.response.rect;
                    let full = Rect::from_x_y_ranges(ui.max_rect().x_range(), rr.y_range()).expand2(vec2(8.0, 2.5)).translate(vec2(0.0, -2.0));
                    ui.interact(full, ui.scope_id().with(("row", i)), Sense::hover()).on_hover_ui_at_pointer(|ui| {
                        ui.label(RichText::new(a.desc()).color(FG));
                    });
                    if ui.rect_contains_pointer(full) {
                        let clip = Rect::from_x_y_ranges(full.x_range(), ui.clip_rect().y_range());
                        ui.painter().with_clip_rect(clip).set(bg, Shape::rect_filled(full, 0.0, ROW));
                    }
                }
            });
        });
        drop(s);
        if self.leave {
            let r = Modal::new(Id::unique("leave")).show(ui.ctx(), |ui| {
                ui.label(RichText::new("winkit is still working, close it anyway?").color(HI));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if link(ui, "[ stay ]", OK) {
                        self.leave = false;
                    }
                    if link(ui, "[ close ]", ERR) {
                        self.quit = true;
                        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                    }
                });
            });
            self.leave &= !r.should_close();
        }
        if let Some(del) = go {
            self.start(ui.ctx().clone(), del);
        }
        if let Some(u) = up {
            self.update(ui.ctx().clone(), u);
        }
    }
}
