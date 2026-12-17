//! The window: Start, Grafik, Pfade, Spielstände, Updates, Info.
//! It only writes the two settings files; AppRun starts the game after "Spielen" (exit code 0).

use crate::backup::{self, Backup};
use crate::conf::{IniFile, KvFile, Settings};
use crate::pad::{Pad, PadAction};
use crate::sys::{self, Ctx};
use crate::theme::{self, BAD, CARD, CYAN, DIM, GOOD, LINE, PANEL, VIOLET, WARN};
use crate::update::{self, Release};
use eframe::egui::{self, Color32, CornerRadius, FontId, Id, Key, Margin, RichText, Stroke, Vec2};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;

pub const EXIT_PLAY: i32 = 0;
pub const EXIT_QUIT: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Start,
    Grafik,
    Pfade,
    Saves,
    Updates,
    Info,
}

const TABS: [(Tab, &str); 6] = [
    (Tab::Start, "▶   Start"),
    (Tab::Grafik, "🎨   Grafik"),
    (Tab::Pfade, "📁   Pfade"),
    (Tab::Saves, "💾   Spielstände"),
    (Tab::Updates, "🔄   Updates"),
    (Tab::Info, "ℹ   Info"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pick {
    Game,
    Home,
    Cache,
    BackupDir,
    Import,
}

enum Done {
    Msg(String),
    Picked(Pick, Option<PathBuf>),
}

struct Job {
    label: String,
    rx: Receiver<Result<Done, String>>,
}

#[derive(Clone)]
enum Confirm {
    Restore(Backup),
    Delete(Backup),
    Import(PathBuf),
    ClearCache,
}

struct Download {
    tag: String,
    done: Arc<AtomicU64>,
    total: u64,
    rx: Receiver<Result<PathBuf, String>>,
}

pub struct App {
    ctx: Ctx,
    conf: KvFile,
    ini: IniFile,
    s: Settings,
    saved: Settings,
    tab: Tab,
    pad: Pad,
    pad_actions: Vec<PadAction>,
    exit: Arc<AtomicI32>,
    frame_no: u64,
    focus_play: bool,
    focus_tab: bool,
    protons: Vec<(String, PathBuf)>,
    game_edit: String,
    home_edit: String,
    cache_edit: String,
    backup_edit: String,
    backups: Vec<Backup>,
    save_stats: Option<(u64, u64)>,
    starts: Vec<String>,
    job: Option<Job>,
    toast: Option<(String, Color32, Instant)>,
    confirm: Option<Confirm>,
    confirm_opened: bool,
    releases: Option<Result<Vec<Release>, String>>,
    update_rx: Option<Receiver<Result<Vec<Release>, String>>>,
    download: Option<Download>,
    installed: Option<PathBuf>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, ctx: Ctx, exit: Arc<AtomicI32>) -> Self {
        theme::fonts(&cc.egui_ctx);
        theme::style(&cc.egui_ctx);
        let conf = KvFile::load(&ctx.conf);
        let ini = IniFile::load(&ctx.user_ini);
        let s = Settings::load(&conf, &ini);
        cc.egui_ctx.set_zoom_factor(s.gui_scale);
        let repaint = cc.egui_ctx.clone();
        let pad = Pad::start(move || repaint.request_repaint());
        let mut app = Self {
            game_edit: s.game.clone(),
            home_edit: s.home_dir.clone(),
            cache_edit: s.cache_dir.clone(),
            backup_edit: s.backup_dir.clone(),
            protons: sys::find_protons(),
            saved: s.clone(),
            s,
            conf,
            ini,
            tab: Tab::Start,
            pad,
            pad_actions: Vec::new(),
            exit,
            frame_no: 0,
            focus_play: true,
            focus_tab: false,
            backups: Vec::new(),
            save_stats: None,
            starts: sys::last_starts(&ctx, 6),
            ctx,
            job: None,
            toast: None,
            confirm: None,
            confirm_opened: false,
            releases: None,
            update_rx: None,
            download: None,
            installed: None,
        };
        app.refresh_saves();
        // for tests and screenshots: open on another tab
        app.tab = match std::env::var("LEONUESEN_GUI_TAB").as_deref() {
            Ok("grafik") => Tab::Grafik,
            Ok("pfade") => Tab::Pfade,
            Ok("saves") => Tab::Saves,
            Ok("updates") => Tab::Updates,
            Ok("info") => Tab::Info,
            _ => Tab::Start,
        };
        if app.s.update_check {
            app.check_updates(&cc.egui_ctx);
        }
        app
    }

    // ---------------------------------------------------------------- state helpers

    fn game_path(&self) -> Option<PathBuf> {
        if self.s.game.is_empty() {
            (!self.ctx.game_found.is_empty()).then(|| PathBuf::from(&self.ctx.game_found)).filter(|p| p.is_file())
        } else {
            Some(PathBuf::from(&self.s.game)).filter(|p| p.is_file())
        }
    }

    fn proton(&self) -> Option<(String, PathBuf)> {
        if self.s.protonpath.is_empty() {
            self.protons.iter().find(|(n, _)| n == "Proton - Experimental").cloned()
        } else {
            let p = PathBuf::from(&self.s.protonpath);
            p.join("proton").is_file().then(|| (p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), p))
        }
    }

    fn effective_profile(&self) -> String {
        if self.s.profile == "auto" { self.ctx.auto_profile.clone() } else { self.s.profile.clone() }
    }

    fn profile_value(&self, key: &str) -> Option<String> {
        let text = std::fs::read_to_string(self.ctx.here.join("profiles").join(format!("{}.env", self.effective_profile()))).ok()?;
        text.lines().rev().find_map(|l| l.trim().strip_prefix(&format!("{key}=")).map(|v| v.trim_matches('"').to_string()))
    }

    fn profile_dir(&self) -> PathBuf {
        self.ctx.profile_dir(&self.s.home_dir)
    }

    fn backup_dir(&self) -> PathBuf {
        self.ctx.backup_dir(&self.s.backup_dir)
    }

    fn refresh_saves(&mut self) {
        self.backups = backup::list(&self.backup_dir());
        let saves = self.profile_dir().join("saves");
        self.save_stats = saves.is_dir().then(|| sys::dir_stats(&saves));
    }

    fn toast(&mut self, text: impl Into<String>, color: Color32) {
        self.toast = Some((text.into(), color, Instant::now()));
    }

    fn spawn(&mut self, ctx: &egui::Context, label: &str, f: impl FnOnce() -> Result<Done, String> + Send + 'static) {
        if self.job.is_some() {
            self.toast("Moment, es läuft noch etwas …", WARN);
            return;
        }
        let (tx, rx) = channel();
        let c = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f());
            c.request_repaint();
        });
        self.job = Some(Job { label: label.to_string(), rx });
    }

    fn pick(&mut self, ctx: &egui::Context, what: Pick, title: &str, start: PathBuf) {
        if !sys::has_kdialog() {
            self.toast("Kein Ordnerdialog (kdialog) gefunden: Pfad bitte ins Feld eintragen.", WARN);
            return;
        }
        let title = title.to_string();
        self.spawn(ctx, "Ordner wählen …", move || Ok(Done::Picked(what, sys::pick_folder(&title, &start))));
    }

    fn check_updates(&mut self, ctx: &egui::Context) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let c = ctx.clone();
        let line = self.ctx.line.clone();
        std::thread::spawn(move || {
            let _ = tx.send(update::fetch(sys::REPO, &line));
            c.request_repaint();
        });
        self.update_rx = Some(rx);
    }

    fn newer(&self) -> Vec<Release> {
        match &self.releases {
            Some(Ok(r)) => update::newer(r, &self.ctx.version).into_iter().cloned().collect(),
            _ => Vec::new(),
        }
    }

    fn play(&mut self, ctx: &egui::Context) {
        if self.game_path().is_none() {
            self.tab = Tab::Pfade;
            self.toast("Erst den Spielordner wählen (files/ mit dem Spiel).", BAD);
            return;
        }
        self.save_now();
        self.exit.store(EXIT_PLAY, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn quit(&mut self, ctx: &egui::Context) {
        self.save_now();
        self.exit.store(EXIT_QUIT, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn save_now(&mut self) {
        if self.s == self.saved {
            return;
        }
        self.s.store(&mut self.conf, &mut self.ini);
        let r = self.conf.save().and_then(|_| self.ini.save());
        if let Err(e) = r {
            self.toast(format!("Einstellungen nicht gespeichert: {e}"), BAD);
        }
        self.saved = self.s.clone();
    }

    // ---------------------------------------------------------------- background results

    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.job {
            if let Ok(r) = job.rx.try_recv() {
                self.job = None;
                match r {
                    Ok(Done::Msg(m)) => {
                        self.toast(m, GOOD);
                        self.refresh_saves();
                    }
                    Ok(Done::Picked(_, None)) => {}
                    Ok(Done::Picked(what, Some(p))) => self.picked(ctx, what, p),
                    Err(e) => {
                        self.toast(e, BAD);
                        self.refresh_saves();
                    }
                }
            }
        }
        if let Some(rx) = &self.update_rx {
            if let Ok(r) = rx.try_recv() {
                self.update_rx = None;
                self.releases = Some(r);
            }
        }
        if let Some(d) = &self.download {
            if let Ok(r) = d.rx.try_recv() {
                let tag = d.tag.clone();
                self.download = None;
                match r {
                    Ok(p) => {
                        self.installed = Some(p);
                        self.toast(format!("{tag} ist installiert. Neu starten, um sie zu nutzen."), GOOD);
                    }
                    Err(e) => self.toast(e, BAD),
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
    }

    fn picked(&mut self, _ctx: &egui::Context, what: Pick, p: PathBuf) {
        let ps = p.to_string_lossy().to_string();
        match what {
            Pick::Game => match sys::resolve_game(&ps) {
                Some(exe) => {
                    self.s.game = exe.to_string_lossy().to_string();
                    self.game_edit = self.s.game.clone();
                    self.toast("Spiel gefunden.", GOOD);
                }
                None => self.toast(format!("In {ps} liegt kein {} (auch nicht in files/).", sys::GAME_EXE), BAD),
            },
            Pick::Home => {
                self.s.home_dir = ps.clone();
                self.home_edit = ps;
                self.refresh_saves();
            }
            Pick::Cache => {
                self.s.cache_dir = ps.clone();
                self.cache_edit = ps;
            }
            Pick::BackupDir => {
                self.s.backup_dir = ps.clone();
                self.backup_edit = ps;
                self.refresh_saves();
            }
            Pick::Import => match backup::import_source(&p, &self.ctx.title_id) {
                Some(src) => {
                    self.confirm = Some(Confirm::Import(src));
                    self.confirm_opened = false;
                }
                None => self.toast(format!("In {ps} fehlen saves/ und storage/ (auch in {}/).", self.ctx.title_id), BAD),
            },
        }
    }

    // ---------------------------------------------------------------- frame parts

    fn header(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("header")
            .frame(egui::Frame::new().fill(PANEL).inner_margin(Margin { left: 22, right: 22, top: 14, bottom: 0 }))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    theme::logo(ui, 58.0);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.label(RichText::new("Leonuesen larp").font(FontId::new(28.0, theme::bold())).color(Color32::WHITE));
                        ui.label(RichText::new(format!("larp über Proton  ·  {}", self.ctx.version)).color(DIM));
                    });
                    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                        ui.add_space(6.0);
                        let gb = self.ctx.vram_gb();
                        let card = if gb > 0 { format!("{}  ·  {} GB", self.ctx.card_label, gb) } else { self.ctx.card_label.clone() };
                        theme::chip(ui, &card, CYAN);
                        if !self.newer().is_empty() {
                            theme::chip(ui, "🔄  Update verfügbar", VIOLET);
                        }
                    });
                });
                ui.add_space(12.0);
                theme::accent_bar(ui, 3.0);
            });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("tabs")
            .resizable(false)
            .exact_size(214.0)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(Margin { left: 14, right: 14, top: 16, bottom: 14 }))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for (t, label) in TABS {
                    let sel = self.tab == t;
                    let text = RichText::new(label).size(17.0).color(if sel { Color32::WHITE } else { theme::TEXT });
                    let r = ui.add(
                        egui::Button::selectable(sel, text).min_size(Vec2::new(ui.available_width(), 46.0)).corner_radius(CornerRadius::same(12)),
                    );
                    theme::ring(ui, &r);
                    if r.clicked() {
                        self.tab = t;
                    }
                    if sel && self.focus_tab {
                        r.request_focus();
                        self.focus_tab = false;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    let help = if self.pad.count > 0 {
                        "🎮  Steuerkreuz: bewegen\nA: wählen · B: zurück\nLB / RB: Reiter\nStart: Spielen"
                    } else {
                        "⌨  Pfeiltasten: bewegen\nEnter: wählen\nStrg+Tab: Reiter\nF5: Spielen"
                    };
                    ui.label(RichText::new(help).color(DIM).size(13.0));
                });
            });
    }

    /// The bar at the bottom, drawn after the tab's content so the controller reaches
    /// "Beenden" and "Spielen" last (Tab order follows drawing order).
    fn bottom(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, PANEL);
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, LINE));
        let inner = rect.shrink2(Vec2::new(22.0, 12.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
            let buttons_w = 140.0 + 10.0 + 210.0;
            ui.allocate_ui(Vec2::new((ui.available_width() - buttons_w - 16.0).max(0.0), 52.0), |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(job) = &self.job {
                        ui.spinner();
                        ui.label(RichText::new(&job.label).color(DIM));
                    } else if let Some((t, c, at)) = &self.toast {
                        if at.elapsed().as_secs() < 8 {
                            ui.add(egui::Label::new(RichText::new(t).color(*c)).truncate());
                            ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                        }
                    }
                });
            });
            ui.add_space((ui.available_width() - buttons_w).max(0.0));
            let quit = ui.add(egui::Button::new("Beenden").min_size(Vec2::new(140.0, 44.0)));
            theme::ring(ui, &quit);
            if quit.clicked() {
                let c = ui.ctx().clone();
                self.quit(&c);
            }
            let ok = self.game_path().is_some();
            let fill = if ok { Color32::from_rgb(0x5b, 0x35, 0xc9) } else { Color32::from_rgb(0x3a, 0x36, 0x48) };
            let r = theme::big_button(ui, "▶  Spielen", fill, Vec2::new(210.0, 52.0));
            let r = if ok { r } else { r.on_hover_text("Erst den Spielordner wählen") };
            if r.clicked() {
                let c = ui.ctx().clone();
                self.play(&c);
            }
            if self.focus_play && ok {
                if r.has_focus() || self.frame_no > 30 {
                    self.focus_play = false;
                } else {
                    r.request_focus();
                    ui.ctx().request_repaint();
                }
            }
        });
    }

    // ---------------------------------------------------------------- tabs

    fn tab_start(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let newer = self.newer();
        if let Some(n) = newer.first() {
            egui::Frame::new()
                .fill(VIOLET.gamma_multiply(0.22))
                .stroke(Stroke::new(1.0, VIOLET))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("🔄").size(22.0));
                        ui.vertical(|ui| {
                            ui.label(RichText::new(format!("Neue Version: {}", n.tag)).strong().color(Color32::WHITE));
                            theme::hint(ui, &format!("veröffentlicht {} · {} neue Version(en)", update::short_date(&n.published), newer.len()));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::button(ui, "Ansehen").clicked() {
                                self.tab = Tab::Updates;
                            }
                        });
                    });
                });
        }
        theme::card(ui, "Bereit zum Spielen?", |ui| {
            match self.game_path() {
                Some(p) => theme::status(ui, Some(true), "Spiel", &p.parent().map(|d| d.display().to_string()).unwrap_or_default()),
                None => {
                    theme::status(ui, Some(false), "Spiel", "nicht gefunden");
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        if theme::button(ui, "📁  Spielordner wählen …").clicked() {
                            let start = self.ctx.appimage.as_ref().and_then(|a| a.parent().map(PathBuf::from)).unwrap_or_else(sys::home);
                            self.pick(&ctx, Pick::Game, "Spielordner (files/ mit dem Spiel)", start);
                        }
                    });
                }
            }
            match self.proton() {
                Some((n, _)) => theme::status(ui, Some(true), "Proton", &n),
                None => theme::status(ui, Some(false), "Proton", "Proton Experimental fehlt: in Steam installieren oder unter Pfade wählen"),
            }
            let prof = self.effective_profile();
            let auto = if self.s.profile == "auto" { " (automatisch)" } else { "" };
            theme::status(ui, None, "Profil", &format!("{}{auto}", profile_name(&prof)));
            let backups = if self.s.backup_on_start {
                match self.backups.iter().find(|b| b.kind == "auto") {
                    Some(b) => format!("Sicherung vor jedem Start · zuletzt {}", sys::local_time(b.mtime, "%d.%m. %H:%M")),
                    None => "Sicherung vor jedem Start (noch keine)".into(),
                }
            } else {
                "automatische Sicherung aus".into()
            };
            theme::status(ui, Some(self.s.backup_on_start), "Spielstände", &backups);
        });
        ui.add_space(6.0);
        theme::card(ui, "Schnellwahl", |ui| {
            ui.label(RichText::new("Frame Generation").strong());
            theme::segmented(ui, &mut self.s.fg, FG_OPTIONS);
            theme::hint(ui, fg_help(&self.s.fg));
            ui.add_space(4.0);
            ui.label(RichText::new("Bildraten-Grenze").strong());
            theme::segmented(ui, &mut self.s.cap, CAP_OPTIONS);
        });
        if !self.starts.is_empty() {
            ui.add_space(6.0);
            theme::card(ui, "Letzte Starts", |ui| {
                for l in self.starts.iter().rev().take(3) {
                    ui.label(RichText::new(compact_start(l)).monospace().color(DIM).size(13.0));
                }
            });
        }
    }

    fn tab_grafik(&mut self, ui: &mut egui::Ui) {
        let auto_label = format!("Automatisch ({})", profile_name(&self.ctx.auto_profile));
        theme::card(ui, "Profil", |ui| {
            let opts = [("auto", auto_label.as_str()), ("6600xt", "RX 6600 XT"), ("6600xt-low", "6600 XT Low"), ("9060xt", "RX 9060 XT"), ("9070", "RX 9070"), ("9070-s", "9070 Series S"), ("legiongos", "Handheld")];
            theme::segmented(ui, &mut self.s.profile, &opts);
            theme::hint(ui, profile_help(&self.effective_profile()));
        });
        ui.add_space(6.0);
        theme::card(ui, "Frame Generation", |ui| {
            theme::segmented(ui, &mut self.s.fg, FG_OPTIONS);
            theme::hint(ui, fg_help(&self.s.fg));
        });
        ui.add_space(6.0);
        let (cfg, cnofg) = (self.profile_value("CAP_FG").unwrap_or("60".into()), self.profile_value("CAP_NOFG").unwrap_or("60".into()));
        theme::card(ui, "Bildraten-Grenze", |ui| {
            theme::segmented(ui, &mut self.s.cap, CAP_OPTIONS);
            theme::hint(ui, &format!("Automatisch: {cfg} mit Lossless, sonst {cnofg} (aus dem Profil)."));
        });
        ui.add_space(6.0);
        theme::card(ui, "Leistungsanzeige (F9)", |ui| {
            theme::segmented(ui, &mut self.s.overlay, &[("small", "Klein"), ("off", "Aus")]);
            theme::hint(ui, "Im Spiel jederzeit mit F9 umschalten; F10 öffnet larps Menü.");
        });
        ui.add_space(6.0);
        theme::card(ui, "Bild-Extras", |ui| {
            theme::hint(ui, "Nur Optik, kein Einfluss auf die Bildrate. Spiel-Standard: alles an.");
            theme::switch(ui, &mut self.s.vignette, "Vignette", "dunkle Bildecken, auch beim Zielen und schnellen Fahren");
            theme::switch(ui, &mut self.s.film_grain, "Filmkorn", "experimentell");
            theme::switch(ui, &mut self.s.lens_flares, "Linsenreflexe", "experimentell");
            ui.add_space(4.0);
            ui.label(RichText::new("Sichtfeld (Third Person, zu Fuß und im Fahrzeug)").strong());
            theme::segmented(ui, &mut self.s.fov, &[("", "Standard"), ("80", "80°"), ("90", "90°"), ("100", "100°"), ("110", "110°"), ("120", "120°")]);
        });
        ui.add_space(6.0);
        let mesa = if self.ctx.mesa.is_empty() { "unbekannt".to_string() } else { self.ctx.mesa.clone() };
        theme::card(ui, "Experimentell", |ui| {
            theme::switch(ui, &mut self.s.vpass, "Heck-Zusatz bei FSR Frame Generation", "zusätzlicher Durchgang gegen Schmieren am eigenen Auto (LARP_FG_VEHICLE_PASS)");
            ui.add_space(4.0);
            ui.label(RichText::new("Raytracing-Absturzschutz (RADV bvh4)").strong());
            theme::segmented(ui, &mut self.s.bvh4, &[("", "Automatisch"), ("on", "An"), ("off", "Aus")]);
            let on_now = self.ctx.rdna4 && (self.ctx.mesa.is_empty() || version_lt(&self.ctx.mesa, "26.3"));
            theme::hint(
                ui,
                &format!(
                    "Gegen „Gerät entfernt“ nach Minuten auf RX 9060/9070 mit Mesa vor 26.3, gleiche Bildrate. Automatisch: {} (Karte {}, Mesa {mesa}).",
                    if on_now { "an" } else { "aus" },
                    if self.ctx.rdna4 { "RDNA 4" } else { "kein RDNA 4" }
                ),
            );
            ui.add_space(4.0);
            theme::switch(
                ui,
                &mut self.s.pack,
                "Kleine Kopien bündeln (LARP_PACK_COPIES)",
                "spart laut larp ~430 MB auf 8-GB-Karten; unter Proton noch ungemessen",
            );
            ui.add_space(4.0);
            theme::switch(
                ui,
                &mut self.s.waterfix,
                "Wasser-Ränder-Fix (LARP_ALIAS_OVERLAP_LIMIT)",
                "gegen rote, blaue oder lila Ränder an Wasserkanten; nur Karten unter 10 GB (dort teilt larp den Speicher), kann etwas VRAM kosten",
            );
        });
        ui.add_space(6.0);
        theme::card(ui, "Textur-Cache (LARP_KEPT_MIPS_MB)", |ui| {
            theme::segmented(ui, &mut self.s.kept_mips, &[("", "Automatisch"), ("256", "256 MB"), ("512", "512 MB"), ("1024", "1 GB"), ("2048", "2 GB")]);
            theme::hint(
                ui,
                "Wie viele gerade ungenutzte Texturen im Grafikspeicher bleiben. Mehr heißt weniger Nachladen, wenn du zurückkommst, braucht aber VRAM. Automatisch: 1/24 des Kartenbudgets (128–512 MB). Mit 16 GB lohnt 1–2 GB, mit 8 GB lieber Automatisch.",
            );
        });
    }

    fn path_row(ui: &mut egui::Ui, edit: &mut String, hint: &str) -> (bool, bool, bool) {
        let mut apply = false;
        let mut browse = false;
        let mut reset = false;
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 330.0).max(200.0);
            let r = ui.add(egui::TextEdit::singleline(edit).desired_width(w).hint_text(hint).margin(Margin::symmetric(8, 7)));
            theme::ring(ui, &r);
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                apply = true;
            }
            if sys::has_kdialog() && theme::button(ui, "Durchsuchen …").clicked() {
                browse = true;
            }
            if theme::button(ui, "Übernehmen").clicked() {
                apply = true;
            }
            if theme::button(ui, "Standard").clicked() {
                reset = true;
            }
        });
        (apply, browse, reset)
    }

    fn tab_pfade(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        theme::card(ui, "Spielordner", |ui| {
            theme::hint(ui, &format!("Der Ordner files/ mit {} oder der Ordner darüber. Leer = neben dem AppImage suchen.", sys::GAME_EXE));
            let (apply, browse, reset) = Self::path_row(ui, &mut self.game_edit, "automatisch neben dem AppImage");
            if apply {
                if self.game_edit.trim().is_empty() {
                    self.s.game.clear();
                } else if let Some(exe) = sys::resolve_game(&self.game_edit) {
                    self.s.game = exe.to_string_lossy().to_string();
                    self.game_edit = self.s.game.clone();
                    self.toast("Spiel gefunden.", GOOD);
                } else {
                    self.toast("Dort liegt das Spiel nicht.", BAD);
                }
            }
            if browse {
                let start = self.game_path().and_then(|p| p.parent().map(PathBuf::from)).unwrap_or_else(sys::home);
                self.pick(&ctx, Pick::Game, "Spielordner (files/ mit dem Spiel)", start);
            }
            if reset {
                self.s.game.clear();
                self.game_edit.clear();
            }
            match self.game_path() {
                Some(p) => theme::status(ui, Some(true), "Gefunden", &p.display().to_string()),
                None => theme::status(ui, Some(false), "Nicht gefunden", "Spiel neben das AppImage legen oder hier wählen"),
            }
        });
        ui.add_space(6.0);
        theme::card(ui, "Proton", |ui| {
            let mut choice = self.s.protonpath.clone();
            let exp = self.protons.iter().any(|(n, _)| n == "Proton - Experimental");
            let auto_label = if exp { "Automatisch (Proton Experimental)" } else { "Automatisch (Proton Experimental, nicht installiert)" };
            let r = ui.add(egui::Button::selectable(choice.is_empty(), auto_label).min_size(Vec2::new(0.0, 36.0)));
            theme::ring(ui, &r);
            if r.clicked() {
                choice.clear();
            }
            for (name, path) in &self.protons {
                let ps = path.to_string_lossy().to_string();
                let r = ui.add(egui::Button::selectable(choice == ps, format!("{name}    {}", path.parent().map(|p| p.display().to_string()).unwrap_or_default())).min_size(Vec2::new(0.0, 36.0)));
                theme::ring(ui, &r);
                if r.clicked() {
                    choice = ps;
                }
            }
            if !self.s.protonpath.is_empty() && !self.protons.iter().any(|(_, p)| p.to_string_lossy() == self.s.protonpath) {
                theme::status(ui, Some(PathBuf::from(&self.s.protonpath).join("proton").is_file()), "Eigener Pfad", &self.s.protonpath);
            }
            self.s.protonpath = choice;
            if theme::button(ui, "🔄  Neu suchen").clicked() {
                self.protons = sys::find_protons();
            }
        });
        ui.add_space(6.0);
        let default_home = self.ctx.home_dir("").display().to_string();
        theme::card(ui, "Datenordner", |ui| {
            theme::hint(ui, "Spielstände, larps Einstellungen, Logs und Cache. Beim Wechsel bleiben die Spielstände im alten Ordner (unter Spielstände übernehmen).");
            let (apply, browse, reset) = Self::path_row(ui, &mut self.home_edit, &default_home);
            if apply {
                self.s.home_dir = self.home_edit.trim().to_string();
                self.refresh_saves();
            }
            if browse {
                self.pick(&ctx, Pick::Home, "Datenordner", self.ctx.home_dir(&self.s.home_dir));
            }
            if reset {
                self.s.home_dir.clear();
                self.home_edit.clear();
                self.refresh_saves();
            }
            theme::status(ui, None, "Spielstände in", &self.profile_dir().join("saves").display().to_string());
        });
        ui.add_space(6.0);
        let default_cache = self.ctx.cache_dir(&self.s.home_dir, "").display().to_string();
        theme::card(ui, "Cache-Ordner", |ui| {
            theme::hint(ui, "Shader, Pipelines und DirectStorage-Cache (bis 64 GB). Ein schnelles Laufwerk hilft beim Laden.");
            let (apply, browse, reset) = Self::path_row(ui, &mut self.cache_edit, &default_cache);
            if apply {
                self.s.cache_dir = self.cache_edit.trim().to_string();
            }
            if browse {
                self.pick(&ctx, Pick::Cache, "Cache-Ordner", self.ctx.cache_dir(&self.s.home_dir, &self.s.cache_dir));
            }
            if reset {
                self.s.cache_dir.clear();
                self.cache_edit.clear();
            }
        });
    }

    fn tab_saves(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let profile = self.profile_dir();
        let saves = profile.join("saves");
        theme::card(ui, "Spielstand-Ordner", |ui| {
            ui.label(RichText::new(saves.display().to_string()).monospace());
            match self.save_stats {
                Some((size, files)) => theme::status(ui, Some(true), "Vorhanden", &format!("{} in {files} Dateien", sys::human_size(size))),
                None => theme::status(ui, None, "Noch leer", "wird beim ersten Speichern im Spiel angelegt"),
            }
            ui.horizontal(|ui| {
                if theme::button(ui, "📂  Ordner öffnen").clicked() {
                    sys::open_path(&profile);
                }
                if theme::button(ui, "📋  Pfad kopieren").clicked() {
                    ui.ctx().copy_text(saves.display().to_string());
                    self.toast("Pfad kopiert.", GOOD);
                }
            });
        });
        ui.add_space(6.0);
        let bdir = self.backup_dir();
        let default_b = self.ctx.backup_dir("").display().to_string();
        theme::card(ui, "Sicherungen", |ui| {
            theme::hint(ui, "Gesichert werden saves/ und storage/ als .tar.gz. Ein anderes Laufwerk oder ein Cloud-Ordner ist ideal.");
            let (apply, browse, reset) = Self::path_row(ui, &mut self.backup_edit, &default_b);
            if apply {
                self.s.backup_dir = self.backup_edit.trim().to_string();
                self.refresh_saves();
            }
            if browse {
                self.pick(&ctx, Pick::BackupDir, "Ordner für Sicherungen", bdir.clone());
            }
            if reset {
                self.s.backup_dir.clear();
                self.backup_edit.clear();
                self.refresh_saves();
            }
            theme::switch(ui, &mut self.s.backup_on_start, "Vor jedem Start sichern", "geht in Sekunden; ältere automatische Sicherungen werden gelöscht");
            ui.horizontal(|ui| {
                ui.label("Automatische behalten:");
                let mut keep = self.s.backup_keep.to_string();
                if theme::segmented(ui, &mut keep, &[("5", "5"), ("10", "10"), ("20", "20"), ("50", "50")]) {
                    self.s.backup_keep = keep.parse().unwrap_or(10);
                }
            });
            ui.horizontal(|ui| {
                let can = backup::has_saves(&profile);
                if ui.add_enabled(can, egui::Button::new("💾  Jetzt sichern").min_size(Vec2::new(0.0, 38.0))).clicked() {
                    let (p, d) = (profile.clone(), bdir.clone());
                    self.spawn(&ctx, "Sichere Spielstände …", move || {
                        backup::create(&p, &d, "manuell", &sys::now_stamp()).map(|f| Done::Msg(format!("Gesichert: {}", f.file_name().unwrap_or_default().to_string_lossy())))
                    });
                }
                if theme::button(ui, "📂  Sicherungen öffnen").clicked() {
                    sys::open_path(&bdir);
                }
            });
        });
        ui.add_space(6.0);
        theme::card(ui, &format!("Vorhandene Sicherungen ({})", self.backups.len()), |ui| {
            if self.backups.is_empty() {
                theme::hint(ui, "Noch keine.");
            }
            let list = self.backups.clone();
            for b in list.iter().take(30) {
                egui::Frame::new().fill(theme::CARD_HI).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(sys::local_time(b.mtime, "%d.%m.%Y  %H:%M")).strong());
                        ui.label(RichText::new(b.kind_label()).color(DIM));
                        ui.label(RichText::new(sys::human_size(b.size)).color(DIM));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::button(ui, "🗑").on_hover_text("Löschen").clicked() {
                                self.confirm = Some(Confirm::Delete(b.clone()));
                                self.confirm_opened = false;
                            }
                            if theme::button(ui, "Wiederherstellen").clicked() {
                                self.confirm = Some(Confirm::Restore(b.clone()));
                                self.confirm_opened = false;
                            }
                        });
                    });
                });
            }
        });
        ui.add_space(6.0);
        theme::card(ui, "Spielstände übernehmen", |ui| {
            theme::hint(
                ui,
                &format!(
                    "Aus einem anderen Ordner (z. B. der xmem-Linie oder einem anderen PC): den Ordner {} mit saves/ und storage/ wählen. Die jetzigen Spielstände werden vorher gesichert und dann ersetzt, nicht gemischt.",
                    self.ctx.title_id
                ),
            );
            if theme::button(ui, "📥  Ordner wählen …").clicked() {
                let old = sys::home().join(".local/share/leonuesen/data");
                self.pick(&ctx, Pick::Import, "Ordner mit saves/ und storage/", if old.is_dir() { old } else { sys::home() });
            }
        });
    }

    fn tab_updates(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        theme::card(ui, "Installiert", |ui| {
            theme::status(ui, None, "Version", &self.ctx.version);
            theme::status(ui, None, "Linie", &format!("{} (Releases {}-v…)", self.ctx.line, self.ctx.line));
            theme::switch(ui, &mut self.s.update_check, "Beim Öffnen nach Updates suchen", "fragt GitHub, ob es eine neuere Version gibt; installiert wird nur auf Knopfdruck");
            ui.horizontal(|ui| {
                let busy = self.update_rx.is_some();
                if ui.add_enabled(!busy, egui::Button::new("🔄  Jetzt suchen").min_size(Vec2::new(0.0, 38.0))).clicked() {
                    self.check_updates(&ctx);
                }
                if busy {
                    ui.spinner();
                    ui.label(RichText::new("frage GitHub …").color(DIM));
                }
            });
        });
        ui.add_space(6.0);
        let releases = match &self.releases {
            None => return,
            Some(Err(e)) => {
                let e = e.clone();
                theme::card(ui, "", |ui| {
                    ui.label(RichText::new(format!("Suche fehlgeschlagen: {e}")).color(BAD));
                });
                return;
            }
            Some(Ok(r)) => r.clone(),
        };
        let newer = update::newer(&releases, &self.ctx.version).into_iter().cloned().collect::<Vec<_>>();
        theme::card(ui, if newer.is_empty() { "Alles aktuell" } else { "Neue Version" }, |ui| {
            let Some(n) = newer.first() else {
                theme::status(ui, Some(true), "Du hast die neueste Version", &self.ctx.version);
                return;
            };
            ui.label(RichText::new(&n.tag).font(FontId::new(20.0, theme::bold())).color(Color32::WHITE));
            theme::hint(ui, &format!("veröffentlicht {}", update::short_date(&n.published)));
            ui.add_space(4.0);
            egui::Frame::new().fill(theme::BG).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::vertical().max_height(220.0).id_salt("notes").show(ui, |ui| {
                    ui.label(RichText::new(n.body.trim()).size(14.5));
                });
            });
            ui.add_space(6.0);
            if let Some(p) = &self.installed {
                theme::status(ui, Some(true), "Installiert", &p.display().to_string());
                theme::hint(ui, "Die alte Version liegt daneben als .old. Beim ersten Start werden Shader neu übersetzt.");
                if theme::big_button(ui, "🔁  Neu starten", Color32::from_rgb(0x5b, 0x35, 0xc9), Vec2::new(240.0, 48.0)).clicked() {
                    let mut cmd = std::process::Command::new(p);
                    cmd.arg("--menu");
                    for k in ["CONF", "USER_INI", "BASE", "HERE", "CARD_LABEL", "VRAM_MB", "AUTO_PROFILE", "RDNA4", "VERSION", "GAME_FOUND", "TITLE_ID", "MESA"] {
                        cmd.env_remove(format!("LEONUESEN_{k}"));
                    }
                    match cmd.spawn() {
                        Ok(_) => {
                            self.save_now();
                            self.exit.store(EXIT_QUIT, Ordering::SeqCst);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        Err(e) => self.toast(format!("Start fehlgeschlagen: {e}"), BAD),
                    }
                }
            } else if let Some(d) = &self.download {
                let got = d.done.load(Ordering::Relaxed);
                let frac = if d.total > 0 { got as f32 / d.total as f32 } else { 0.0 };
                ui.add(
                    egui::ProgressBar::new(frac.min(1.0))
                        .desired_height(26.0)
                        .text(format!("{} von {}", sys::human_size(got), sys::human_size(d.total)))
                        .fill(VIOLET),
                );
            } else {
                match &self.ctx.appimage {
                    Some(target) if n.appimage_url.is_some() => {
                        let label = format!("⬇  Installieren ({})", sys::human_size(n.appimage_size));
                        if theme::big_button(ui, &label, Color32::from_rgb(0x5b, 0x35, 0xc9), Vec2::new(280.0, 48.0)).clicked() {
                            let (rel, target) = (n.clone(), target.clone());
                            let done = Arc::new(AtomicU64::new(0));
                            let (tx, rx) = channel();
                            let (d2, c) = (done.clone(), ctx.clone());
                            std::thread::spawn(move || {
                                let _ = tx.send(update::install(&rel, &target, d2));
                                c.request_repaint();
                            });
                            self.download = Some(Download { tag: n.tag.clone(), done, total: n.appimage_size, rx });
                        }
                        theme::hint(ui, "Lädt neben das laufende AppImage, prüft die SHA-256-Summe und tauscht es aus. Spielstände und Einstellungen bleiben.");
                    }
                    Some(_) => theme::hint(ui, "Diese Version hat (noch) kein AppImage, der Build läuft vielleicht noch."),
                    None => theme::hint(ui, "Installieren geht nur, wenn das Fenster aus dem AppImage kommt."),
                }
            }
        });
        ui.add_space(6.0);
        theme::card(ui, "Letzte Versionen", |ui| {
            for r in releases.iter().take(8) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&r.tag).monospace());
                    ui.label(RichText::new(update::short_date(&r.published)).color(DIM));
                    if r.tag == self.ctx.version {
                        theme::chip(ui, "installiert", GOOD);
                    } else if newer.iter().any(|n| n.tag == r.tag) {
                        theme::chip(ui, "neu", VIOLET);
                    }
                });
            }
        });
    }

    fn tab_info(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        theme::card(ui, "System", |ui| {
            let gb = self.ctx.vram_gb();
            theme::status(ui, None, "Karte", &format!("{}{}", self.ctx.card_label, if gb > 0 { format!(" · {gb} GB") } else { String::new() }));
            theme::status(ui, None, "Automatisches Profil", profile_name(&self.ctx.auto_profile));
            if !self.ctx.mesa.is_empty() {
                theme::status(ui, None, "Mesa", &self.ctx.mesa);
            }
            theme::status(ui, None, "Version", &self.ctx.version);
            if let Some(a) = &self.ctx.appimage {
                theme::status(ui, None, "AppImage", &a.display().to_string());
            }
            theme::status(ui, None, "Einstellungen", &self.ctx.conf.display().to_string());
            theme::status(ui, None, "Controller", &if self.pad.count > 0 { format!("{} erkannt", self.pad.count) } else { "keiner lesbar".into() });
        });
        ui.add_space(6.0);
        theme::card(ui, "Komfort", |ui| {
            theme::switch(
                ui,
                &mut self.s.keep_awake,
                "Bildschirm wach halten, solange das Spiel läuft",
                "Controller-Eingaben zählen für den Bildschirmschoner nicht; im Desktop-Modus (KDE) hält das den Bildschirm an, im Steam-Spielmodus ist es nicht nötig",
            );
            theme::switch(ui, &mut self.s.menu, "Dieses Fenster beim Start zeigen", "aus: startet sofort mit den gespeicherten Einstellungen; das Fenster kommt mit --menu zurück oder wenn das Spiel fehlt");
            ui.add_space(4.0);
            ui.label(RichText::new("Größe der Oberfläche").strong());
            let mut scale = format!("{:.2}", self.s.gui_scale);
            if theme::segmented(ui, &mut scale, &[("0.90", "90 %"), ("1.00", "100 %"), ("1.25", "125 %"), ("1.50", "150 %")]) {
                self.s.gui_scale = scale.parse().unwrap_or(1.0);
                ctx.set_zoom_factor(self.s.gui_scale);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if theme::button(ui, "🖥  Startmenü-Eintrag anlegen").clicked() {
                    match sys::install_desktop_entry(&self.ctx) {
                        Ok(_) => self.toast("Angelegt. In Steam: Spiel hinzufügen → Nicht-Steam-Spiel → Leonuesen larp.", GOOD),
                        Err(e) => self.toast(format!("Nicht angelegt: {e}"), BAD),
                    }
                }
            });
        });
        ui.add_space(6.0);
        theme::card(ui, "Wartung", |ui| {
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, "📂  Logs öffnen").clicked() {
                    sys::open_path(&self.ctx.logs_dir());
                }
                if theme::button(ui, "📦  Log-Paket erstellen").clicked() {
                    let (c, h) = (self.ctx.clone(), self.s.home_dir.clone());
                    self.spawn(&ctx, "Packe Logs …", move || sys::pack_logs(&c, &h).map(|p| Done::Msg(format!("Log-Paket: {}", p.display()))));
                }
                if theme::button(ui, "🧹  Cache leeren …").clicked() {
                    self.confirm = Some(Confirm::ClearCache);
                    self.confirm_opened = false;
                }
            });
            theme::hint(ui, "Log-Paket: für Fehlerberichte (landet im Home-Ordner). Cache leeren: nur bei Grafikfehlern nach Updates nötig.");
        });
        if !self.starts.is_empty() {
            ui.add_space(6.0);
            theme::card(ui, "Letzte Starts", |ui| {
                for l in self.starts.iter().rev() {
                    ui.label(RichText::new(l).monospace().size(12.5).color(DIM));
                }
            });
        }
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(c) = self.confirm.clone() else { return };
        let (title, text, yes) = match &c {
            Confirm::Restore(b) => (
                "Sicherung wiederherstellen?",
                format!("Die Spielstände vom {} kommen zurück. Die jetzigen werden vorher gesichert.", sys::local_time(b.mtime, "%d.%m.%Y %H:%M")),
                "Wiederherstellen",
            ),
            Confirm::Delete(b) => ("Sicherung löschen?", format!("{} wird endgültig gelöscht.", b.name), "Löschen"),
            Confirm::Import(src) => (
                "Spielstände übernehmen?",
                format!("Aus {}\nDie jetzigen Spielstände werden gesichert und dann ersetzt.", src.display()),
                "Übernehmen",
            ),
            Confirm::ClearCache => (
                "Cache leeren?",
                "Shader und Pipelines werden beim nächsten Start neu gebaut (dauert einige Minuten).".to_string(),
                "Leeren",
            ),
        };
        let mut answer = None;
        egui::Modal::new(Id::unique("leonuesen-confirm")).frame(egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(24)).fill(CARD).stroke(Stroke::new(1.0, LINE))).show(ctx, |ui| {
            ui.set_max_width(520.0);
            ui.label(RichText::new(title).font(FontId::new(21.0, theme::bold())).color(Color32::WHITE));
            ui.add_space(6.0);
            ui.label(text);
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                let no = theme::button(ui, "  Abbrechen  ");
                if !self.confirm_opened {
                    no.request_focus();
                    ui.ctx().request_repaint();
                    self.confirm_opened = no.has_focus();
                }
                if no.clicked() {
                    answer = Some(false);
                }
                let danger = matches!(c, Confirm::Delete(_) | Confirm::ClearCache);
                let fill = if danger { Color32::from_rgb(0x9b, 0x2c, 0x2c) } else { Color32::from_rgb(0x5b, 0x35, 0xc9) };
                if ui.add(egui::Button::new(RichText::new(format!("  {yes}  ")).color(Color32::WHITE)).fill(fill).min_size(Vec2::new(0.0, 36.0))).clicked() {
                    answer = Some(true);
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                answer = Some(false);
            }
        });
        let Some(yes) = answer else { return };
        self.confirm = None;
        if !yes {
            return;
        }
        let (profile, bdir) = (self.profile_dir(), self.backup_dir());
        match c {
            Confirm::Restore(b) => self.spawn(ctx, "Stelle wieder her …", move || {
                backup::restore(&b.path, &profile, &bdir, &sys::now_stamp()).map(|_| Done::Msg("Wiederhergestellt. Die vorherigen Spielstände sind gesichert.".into()))
            }),
            Confirm::Delete(b) => match std::fs::remove_file(&b.path) {
                Ok(_) => {
                    self.toast("Gelöscht.", GOOD);
                    self.refresh_saves();
                }
                Err(e) => self.toast(format!("Nicht gelöscht: {e}"), BAD),
            },
            Confirm::Import(src) => self.spawn(ctx, "Übernehme Spielstände …", move || {
                backup::import(&src, &profile, &bdir, &sys::now_stamp()).map(|_| Done::Msg("Übernommen. Die vorherigen Spielstände sind gesichert.".into()))
            }),
            Confirm::ClearCache => {
                let (c, h, k) = (self.ctx.clone(), self.s.home_dir.clone(), self.s.cache_dir.clone());
                self.spawn(ctx, "Leere Cache …", move || sys::clear_cache(&c, &h, &k).map(|n| Done::Msg(format!("Cache geleert ({} frei).", sys::human_size(n)))))
            }
        }
    }
}

const FG_OPTIONS: &[(&str, &str)] = &[("off", "Aus"), ("fsr", "FSR 2×"), ("mvfg", "MVFG 2×"), ("lsfg2", "Lossless 2×"), ("lsfg3", "Lossless 3×")];
const CAP_OPTIONS: &[(&str, &str)] = &[("auto", "Automatisch"), ("30", "30"), ("40", "40"), ("60", "60"), ("off", "Keine (60)")];

fn fg_help(fg: &str) -> &'static str {
    match fg {
        "off" => "Keine Zwischenbilder: niedrigste Latenz.",
        "fsr" => "FSR Frame Generation in larp: am flüssigsten, mit Heck-Fix am eigenen Auto.",
        "mvfg" => "MVFG in larp: kein Schmieren am Auto, etwas weniger flüssig als FSR.",
        "lsfg2" => "Lossless Scaling (lsfg-vk) doppelt: braucht lsfg-vk und Lossless Scaling in Steam.",
        "lsfg3" => "Lossless Scaling (lsfg-vk) dreifach: braucht lsfg-vk und Lossless Scaling in Steam.",
        _ => "",
    }
}

fn profile_name(p: &str) -> &'static str {
    match p {
        "6600xt" => "RX 6600 XT",
        "6600xt-low" => "RX 6600 XT Low",
        "9060xt" => "RX 9060 XT",
        "9070" => "RX 9070",
        "9070-s" => "RX 9070 Series S",
        "legiongos" => "Legion Go S / Handheld",
        _ => "unbekannt",
    }
}

fn profile_help(p: &str) -> &'static str {
    match p {
        "6600xt" => "8 GB: Series-S-Modus mit Speicherbremse, FSR Balanced (1120×624 → 1080p), RT-Schatten, Partikelschatten und Spiegelungen sparsam.",
        "6600xt-low" => "Wie RX 6600 XT, dazu weniger Objekte: Detailweite 0,75 und kleine Objekte früher ausgeblendet. Mehr fps in der Stadt, Details tauchen später auf.",
        "9060xt" => "16 GB: Series-X-Modus, FSR Balanced, RT-Schatten aus. Ein Startwert, noch nicht gemessen.",
        "9070" => "16 GB: Series-X-Modus, FSR Qualität (1280×720 → 1080p), sonst die Werte des Spiels, nur ohne Bewegungsunschärfe.",
        "9070-s" => "Wie RX 9070, aber im Series-S-Modus: mehr fps in der Stadt (geschätzt 50–60 statt 35–45 nativ), dafür etwas gröbere Texturen und Details. Alle Effekte bleiben an, kein Speicherdeckel. Nur von Hand wählbar, automatisch bleibt Series X.",
        "legiongos" => "Handheld mit geteiltem Speicher (Legion Go S, andere AMD-APUs): Series-S-Modus, FSR Performance (960×540 → 1080p) mit etwas Schärfe, Texturen wie im Spiel, larps Modus für geteilten Speicher. Noch nicht auf dem Gerät gemessen.",
        _ => "",
    }
}

fn version_lt(a: &str, b: &str) -> bool {
    let p = |s: &str| s.split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    p(a) < p(b)
}

/// "2026-12-11 06:30:00 profile=9070 card=… fg=fsr …" → "11.12. 06:30  9070  fsr  cap=60"
fn compact_start(l: &str) -> String {
    let mut parts = l.split_whitespace();
    let date = parts.next().unwrap_or("");
    let time = parts.next().unwrap_or("");
    let d: Vec<&str> = date.split('-').collect();
    let when = if d.len() == 3 { format!("{}.{}. {}", d[2], d[1], time.get(..5).unwrap_or(time)) } else { date.to_string() };
    let get = |k: &str| l.split_whitespace().find_map(|w| w.strip_prefix(&format!("{k}="))).unwrap_or("").to_string();
    format!("{when}   {}   FG {}   Grenze {}", get("profile"), get("fg"), get("cap"))
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        for a in self.pad.drain() {
            // up/down walk the widgets in order (Shift+Tab / Tab): egui's arrow search only looks
            // straight up or down and misses a button further to the side
            let (key, modifiers) = match a {
                PadAction::Up => (Key::Tab, egui::Modifiers::SHIFT),
                PadAction::Down => (Key::Tab, egui::Modifiers::NONE),
                PadAction::Left => (Key::ArrowLeft, egui::Modifiers::NONE),
                PadAction::Right => (Key::ArrowRight, egui::Modifiers::NONE),
                PadAction::Select => (Key::Enter, egui::Modifiers::NONE),
                PadAction::Back => (Key::Escape, egui::Modifiers::NONE),
                other => {
                    self.pad_actions.push(other);
                    continue;
                }
            };
            for pressed in [true, false] {
                raw.events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frame_no += 1;
        if self.frame_no < 5 {
            ctx.request_repaint();
        }
        self.poll(&ctx);

        // controller and keyboard shortcuts
        let idx = TABS.iter().position(|(t, _)| *t == self.tab).unwrap_or(0);
        let mut actions = std::mem::take(&mut self.pad_actions);
        ctx.input(|i| {
            if i.key_pressed(Key::F5) {
                actions.push(PadAction::Play);
            }
            if i.modifiers.ctrl && i.key_pressed(Key::Tab) {
                actions.push(if i.modifiers.shift { PadAction::PrevTab } else { PadAction::NextTab });
            }
        });
        for a in actions {
            match a {
                PadAction::NextTab if self.confirm.is_none() => {
                    self.tab = TABS[(idx + 1) % TABS.len()].0;
                    self.focus_tab = true;
                }
                PadAction::PrevTab if self.confirm.is_none() => {
                    self.tab = TABS[(idx + TABS.len() - 1) % TABS.len()].0;
                    self.focus_tab = true;
                }
                PadAction::Play if self.confirm.is_none() => self.play(&ctx),
                _ => {}
            }
        }

        self.header(ui);
        self.sidebar(ui);
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let full = ui.max_rect();
            let bar_top = full.bottom() - 76.0;
            let content = egui::Rect::from_min_max(full.min, egui::pos2(full.right(), bar_top));
            let bar = egui::Rect::from_min_max(egui::pos2(full.left(), bar_top), full.max);
            ui.painter().rect_filled(content, 0.0, theme::BG);
            ui.scope_builder(egui::UiBuilder::new().max_rect(content.shrink2(Vec2::new(0.0, 0.0))), |ui| {
                egui::Frame::new().inner_margin(Margin { left: 22, right: 14, top: 18, bottom: 4 }).show(ui, |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(self.tab as u8).show(ui, |ui| {
                        ui.set_max_width(ui.available_width().min(980.0));
                        match self.tab {
                            Tab::Start => self.tab_start(ui),
                            Tab::Grafik => self.tab_grafik(ui),
                            Tab::Pfade => self.tab_pfade(ui),
                            Tab::Saves => self.tab_saves(ui),
                            Tab::Updates => self.tab_updates(ui),
                            Tab::Info => self.tab_info(ui),
                        }
                        ui.add_space(16.0);
                    });
                });
            });
            ui.scope_builder(egui::UiBuilder::new().max_rect(bar), |ui| self.bottom(ui));
        });
        self.confirm_dialog(&ctx);
        self.save_now();
    }

    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        theme::BG.to_normalized_gamma_f32()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_lines_are_short() {
        let l = "2026-12-11 06:30:12 profile=9070 card=RX 9070 / 9070 XT vram=16304MB fg=fsr vpass=0 bvh4=1 (mesa 26.2) cap=60 scale=quality args=--console series-x";
        assert_eq!(compact_start(l), "11.12. 06:30   9070   FG fsr   Grenze 60");
        assert!(version_lt("26.2", "26.3") && !version_lt("26.10", "26.3"));
    }
}
