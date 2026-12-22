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
}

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
        let sh: Sh = Arc::new(Mutex::new(Shared { rows: APPS.iter().map(|_| Row::default()).collect(), ..Default::default() }));
        for i in 0..APPS.len() {
            let (sh, ctx) = (sh.clone(), ctx.clone());
            thread::spawn(move || {
                let r = core::resolve(&APPS[i]).map_err(|e| e.to_string());
                sh.lock().unwrap().rows[i].rel = Some(r);
                ctx.request_repaint();
            });
        }
        Self {
            sh,
            sel: vec![false; APPS.len()],
            port: APPS.iter().map(|a| a.inst.is_empty()).collect(),
            q: String::new(),
            cat: "all",
            dir: r"C:\Portable".into(),
            br: detect(),
        }
    }

    fn start(&mut self, ctx: Context, del: bool) {
        let jobs: Vec<(usize, bool)> = (0..APPS.len()).filter(|&i| self.sel[i] && (!del || APPS[i].cat == "ext")).map(|i| (i, del || self.port[i])).collect();
        {
            let mut s = self.sh.lock().unwrap();
            s.busy = true;
            for &(i, _) in &jobs {
                s.rows[i].st = St::Busy("queued".into());
            }
        }
        let (sh, dir, br) = (self.sh.clone(), PathBuf::from(self.dir.trim()), self.br);
        thread::spawn(move || {
            let stage = core::stage().map_err(|e| format!("temp folder: {e}"));
            for (i, port) in jobs {
                let r = stage.clone().map_err(Into::into).and_then(|d| {
                    let tmp = d.join(i.to_string());
                    let r = catch_unwind(AssertUnwindSafe(|| job(&sh, &ctx, i, port, &dir, &tmp, br))).unwrap_or_else(|_| Err("internal error".into()));
                    let _ = std::fs::remove_dir_all(&tmp);
                    r
                });
                let mut s = sh.lock().unwrap();
                let name = shown(i, br).0;
                let (st, line) = match r {
                    Ok(()) if matches!(APPS[i].src, Src::Ext(_)) => (St::Done, (format!("{name}: {}", if port { "removed (restart browser)" } else if br[2] && APPS[i].name != "Ghostery" { "added, restart helium and enable it in chrome://extensions" } else { "added (restart browser)" }), DIM)),
                    Ok(()) if port => (St::Done, (format!("{name}: unpacked to {}", dir.join(name.trim_start_matches("└ ")).display()), DIM)),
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
        let last = Cell::new(u64::MAX);
        core::download(&url, tmp, &|d, t| {
            let p = if t > 0 { d * 100 / t } else { d >> 20 };
            if p != last.replace(p) {
                set(if t > 0 { format!("{p}%") } else { format!("{p} MB") });
            }
        })
    };
    let fresh = || {
        set("resolve".into());
        fetch(core::resolve(&APPS[i])?)
    };
    // a link found at startup may have expired since
    let file = match cached {
        Some(Ok(r)) if !matches!(APPS[i].src, Src::Tpu(_)) => fetch(r).or_else(|_| fresh()),
        _ => fresh().or_else(|_| fresh()),
    }?;
    set(if port { "unpack" } else { "install" }.into());
    let a = &APPS[i];
    match a.hook {
        Some(h) => h(&file),
        None if port => core::portable(&file, &dir.join(a.name.trim_start_matches("└ ")), a.signer),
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
        let s = sh.lock().unwrap();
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
        let mut go = None;

        Panel::top("top").frame(pad).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("winkit").color(HI));
                ui.label(RichText::new(format!("{} apps", APPS.iter().filter(|a| a.cat != "ext").count())).color(DIM));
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
                    ui.add(TextEdit::singleline(&mut self.dir).frame(Frame::NONE).desired_width(260.0));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if s.busy {
                        ui.label(RichText::new("working...").color(WARN));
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
                            None => ("...".to_string(), DIM),
                            Some(Ok(r)) => (r.ver.clone(), DIM),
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
        if let Some(del) = go {
            self.start(ui.ctx().clone(), del);
        }
    }
}
