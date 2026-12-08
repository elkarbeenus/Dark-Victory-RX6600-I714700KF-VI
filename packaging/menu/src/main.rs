//! Leonuesen's settings menu while the game runs (F1 in the game's window).
//!
//! The launcher starts it with the menu's current values as arguments
//! (`KEY=VALUE`, the keys of its `menu.conf`) and reads what it prints when
//! it closes: a line `set KEY=VALUE` for each setting changed, then
//! `action back`, `action restart`, `action measure` (a restart as a
//! measuring run) or `action quit`. It changes no file
//! itself; the launcher writes the settings and ends or restarts the game.
//! The look follows LaküenRecomp's builder (its dark theme and colours).
//!
//! `--launcher`: the window before the game. It shows the game folder, the
//! state of the shader cache and an update when there is one, and the same
//! settings; it prints the settings changed and `action play`, `action
//! measure`, `action update`, `action folder` (choose another game folder),
//! `action logs` or `action quit`.
//!
//! `--progress <file>`: a window for the launcher's long steps (the shader
//! prebuild, an update's download). It reads `<phase> <done> <total>
//! <seconds>` from the file twice a second until the launcher ends it;
//! `--label`, `--note`, and `--bytes` when the numbers are bytes.

use std::cell::RefCell;
use std::rc::Rc;

use eframe::egui;
use egui::{Color32, FontId, RichText, Rounding, Stroke, TextStyle};

const PAGE: Color32 = Color32::from_rgb(0x14, 0x16, 0x1A);
const RAISED: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x24);
const RAISED_HOVER: Color32 = Color32::from_rgb(0x23, 0x27, 0x2D);
const LINE: Color32 = Color32::from_rgb(0x2C, 0x30, 0x37);
const LINE_STRONG: Color32 = Color32::from_rgb(0x3D, 0x43, 0x4C);
const INK: Color32 = Color32::from_rgb(0xED, 0xEF, 0xF2);
const INK_SOFT: Color32 = Color32::from_rgb(0xA2, 0xA9, 0xB3);
const INK_FAINT: Color32 = Color32::from_rgb(0x6E, 0x76, 0x81);
const BRAND: Color32 = Color32::from_rgb(0x3D, 0x63, 0xE6);
const BRAND_HOVER: Color32 = Color32::from_rgb(0x4B, 0x70, 0xF0);
const GO: Color32 = Color32::from_rgb(0x5F, 0xB0, 0x8A);
const GO_HOVER: Color32 = Color32::from_rgb(0x70, 0xC0, 0x9A);
const GO_INK: Color32 = Color32::from_rgb(0x06, 0x15, 0x0E);
const WARN: Color32 = Color32::from_rgb(0xE2, 0xB8, 0x6B);
const BAD: Color32 = Color32::from_rgb(0xE2, 0x77, 0x6B);

/// The settings the menu shows, as the launcher's keys hold them.
#[derive(Clone, PartialEq)]
struct Values {
    /// The start window's quality (`LEONUESEN_QUALITY`, the xmem line): 0 auto
    /// (by the card), 1 game (the game's own picture, nothing cut, a few
    /// safe extras), 2 original (nothing cut), 3 high, 4 medium, 5 low,
    /// 6 own (no preset).
    quality: usize,
    fullscreen: bool,
    /// The screen the game takes in full screen (`LEONUESEN_SCREEN`, an
    /// output's name): 0 auto (the primary), else 1 + its place in `screens`.
    screen: usize,
    /// The screens the launcher found (`SCREENS`), left to right: the
    /// output's name and its label.
    screens: Vec<(String, String)>,
    hud: bool,
    ambient: f32,
    /// How much the scene is sharpened on the way to the screen (0 to 1):
    /// `LEONUESEN_CAS`, the layer's CAS (VICTORY_SHARPEN; xmem PR #679).
    sharpen: f32,
    /// `LEONUESEN_NIGHT_LIFT`: at night more indirect light in the shade and
    /// a lifted shadow toe (VICTORY_AMBIENT_NIGHT, VICTORY_SHADOW_LIFT).
    night_lift: bool,
    /// `LEONUESEN_GEOMETRY`: the title's streamed geometry copied once to
    /// the card (VICTORY_GEOMETRY_ON_CARD; xmem PR #611).
    geometry: bool,
    /// How much of the light around reflections may hold (0: the game's).
    reflect: f32,
    /// The console profile (`LEONUESEN_CONSOLE`): 0 auto (by the card's
    /// memory: Series X from 12 GB), 1 Series S, 2 Series X.
    console: usize,
    /// Lossless Scaling's frame generation through lsfg-vk
    /// (`LEONUESEN_LSFG`): 0 off, 1 to 3 for 2x to 4x.
    lsfg: usize,
    /// `LEONUESEN_PAGING`: VICTORY_RESIDENCY_STICKY and VICTORY_KICK_SPLIT.
    paging: bool,
    /// `LEONUESEN_RT`: ray tracing (the title's traced indirect light in
    /// place of the layer's estimate), off by default under every quality.
    rt: bool,
    /// `LEONUESEN_VRS`: the title's variable rate shading.
    vrs: bool,
    /// `LEONUESEN_ASYNC_COMPUTE`: the title's compute on a queue of its own.
    async_compute: bool,
    /// Where the card reads the title's memory: 0 copies on the card (the
    /// default), 1 copies in the PC's memory, 2 in place (play.ps1).
    memory: usize,
    /// The title's own upscaler (the default) or FidelityFX.
    fsr: bool,
    /// Blocks the title wrote go up whole at every refresh while they rest,
    /// as before, not by what differs (`VICTORY_REST_DIFF=0`).
    whole_uploads: bool,
    /// 0 off, 1 FidelityFX (2x), 2 to 4 our own 2x to 4x.
    framegen: usize,
    /// The title's own graphics settings (`LEONUESEN_GRAPHICS`): 0 as the
    /// title had them (`game`), 1 low (`performance`), 2 lowest
    /// (`maximal`, the default).
    graphics: usize,
    /// Steam's performance overlay (MangoHud, `LEONUESEN_HUD`; on unless 0).
    mango: bool,
    /// The title's settings one by one over the step (`LEONUESEN_CUSTOM`):
    /// detail at a distance, grass, small objects left out, texture levels a
    /// frame, screen-space reflection samples (1, 2), water reflections (low,
    /// high), anisotropic filtering (4x, 8x, 16x).
    custom: bool,
    lod: f32,
    grass: f32,
    cull: f32,
    texspeed: f32,
    ssro: usize,
    water: usize,
    aniso: usize,
    /// The frame rate MangoHud holds the pictures to (`LEONUESEN_FPS_LIMIT`),
    /// an index into [`FPS_LIMITS`]: even frame times; 0 the card's own
    /// (RX 9000: 60 with frame generation, 30 native), 1 none.
    fps_limit: usize,
}

/// The frame limits the menu offers (pictures shown a second, frame
/// generation's counted): empty is the card's own (the launcher's), 0 none.
const FPS_LIMITS: [&str; 6] = ["", "0", "20", "24", "30", "60"];

const MEMORY: [&str; 3] = ["card", "copies", "ps1"];

/// Steps of a setting as buttons: the one nearest `value` shown chosen, a
/// click sets `value` to that step's number.
fn level(ui: &mut egui::Ui, value: &mut f32, values: &[f32], labels: &[&str]) {
    let mut chosen = values
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - *value).abs().total_cmp(&(b.1 - *value).abs()))
        .map_or(0, |(i, _)| i);
    let was = chosen;
    choices(ui, &mut chosen, labels);
    if chosen != was {
        if let Some(&v) = values.get(chosen) {
            *value = v;
        }
    }
}

/// A setting's number, `default` when unset or not a number, within `low..=high`.
fn number(value: &str, default: f32, low: f32, high: f32) -> f32 {
    value.parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(default).clamp(low, high)
}

fn on(value: &str) -> bool {
    !value.is_empty() && value != "0"
}

impl Values {
    /// Whether something changed that only a new start of the game takes
    /// (the picture's sliders take effect while it runs).
    fn needs_restart(&self, before: &Values) -> bool {
        // (Frame generation switches while the game runs, except to and from off.)
        let framegen = |n: usize| usize::from(n != 0);
        let live = |v: &Values| Values {
            ambient: 0.0,
            reflect: 0.0,
            hud: false,
            framegen: framegen(v.framegen),
            ..v.clone()
        };
        live(self) != live(before)
    }

    fn from_args(args: &[(String, String)]) -> Values {
        let get = |key: &str| args.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("");
        // SCREENS=name@WxH,name@WxH,... left to right (the launcher's xrandr).
        let found: Vec<(String, String)> = get("SCREENS")
            .split(',')
            .filter_map(|s| s.split_once('@'))
            .map(|(name, size)| (name.to_owned(), size.replace('x', "×")))
            .collect();
        let last = found.len().saturating_sub(1);
        let screens: Vec<(String, String)> = found
            .iter()
            .enumerate()
            .map(|(i, (name, size))| {
                let side = match i {
                    0 => "Links",
                    i if i == last => "Rechts",
                    _ => "Mitte",
                };
                (name.clone(), format!("{side} · {size}"))
            })
            .collect();
        let ambient = get("VICTORY_AMBIENT").parse::<f32>().ok().filter(|a| a.is_finite()).unwrap_or(0.8);
        // (VICTORY_SHARPEN is the Dark line's, which shares the settings file.)
        let sharpen = get("LEONUESEN_CAS").parse::<f32>().ok().filter(|a| a.is_finite()).unwrap_or(0.0);
        let reflect = get("VICTORY_AMBIENT_REFLECT").parse::<f32>().ok().filter(|a| a.is_finite()).unwrap_or(0.5);
        Values {
            quality: match get("LEONUESEN_QUALITY") {
                "game" => 1,
                "original" => 2,
                "high" => 3,
                "medium" => 4,
                "low" => 5,
                "own" => 6,
                _ => 0,
            },
            fullscreen: on(get("LEONUESEN_FULLSCREEN")),
            screen: screens.iter().position(|(name, _)| name == get("LEONUESEN_SCREEN")).map_or(0, |i| i + 1),
            screens: screens.clone(),
            hud: on(get("VICTORY_FPS")),
            ambient: (ambient.clamp(0.0, 2.0) * 10.0).round() / 10.0,
            sharpen: (sharpen.clamp(0.0, 1.0) * 10.0).round() / 10.0,
            night_lift: on(get("LEONUESEN_NIGHT_LIFT")),
            geometry: on(get("LEONUESEN_GEOMETRY")),
            reflect: (reflect.clamp(0.0, 1.5) * 10.0).round() / 10.0,
            console: match get("LEONUESEN_CONSOLE") {
                "series-s" => 1,
                "series-x" => 2,
                _ => 0,
            },
            paging: on(get("LEONUESEN_PAGING")),
            rt: on(get("LEONUESEN_RT")),
            vrs: on(get("LEONUESEN_VRS")),
            async_compute: on(get("LEONUESEN_ASYNC_COMPUTE")),
            lsfg: match get("LEONUESEN_LSFG") {
                "2" => 1,
                "3" => 2,
                "4" => 3,
                _ => 0,
            },
            memory: match get("LEONUESEN_BUFFERS") {
                "copies" => 1,
                "ps1" | "pc" => 2,
                _ => 0,
            },
            fsr: get("LEONUESEN_UPSCALER") == "fsr",
            whole_uploads: get("LEONUESEN_UPLOAD") == "whole",
            // The xmem line has AMD's 2x only: every other value is on.
            framegen: usize::from(get("LEONUESEN_FRAMEGEN") != "0"),
            graphics: match get("LEONUESEN_GRAPHICS") {
                "game" => 0,
                "performance" => 1,
                _ => 2,
            },
            mango: get("LEONUESEN_HUD") != "0",
            custom: get("LEONUESEN_CUSTOM") == "1",
            lod: number(get("LEONUESEN_LOD"), 0.5, 0.3, 1.0),
            grass: number(get("LEONUESEN_GRASS"), 0.2, 0.0, 0.8),
            cull: number(get("LEONUESEN_CULL"), 2.5, 1.0, 4.0),
            texspeed: number(get("LEONUESEN_TEXSPEED"), 10.0, 5.0, 20.0),
            ssro: usize::from(get("LEONUESEN_SSRO") != "1"),
            water: usize::from(get("LEONUESEN_WATER") == "high"),
            aniso: match get("LEONUESEN_ANISO") {
                "4" => 0,
                "16" => 2,
                _ => 1,
            },
            fps_limit: FPS_LIMITS.iter().position(|&l| l == get("LEONUESEN_FPS_LIMIT").trim()).unwrap_or(0),
        }
    }

    /// The launcher's key and value for each setting.
    fn pairs(&self) -> Vec<(&'static str, String)> {
        let flag = |b: bool| if b { "1" } else { "0" }.to_owned();
        vec![
            ("LEONUESEN_QUALITY", ["auto", "game", "original", "high", "medium", "low", "own"][self.quality.min(6)].to_owned()),
            ("LEONUESEN_FULLSCREEN", flag(self.fullscreen)),
            (
                "LEONUESEN_SCREEN",
                self.screen.checked_sub(1).and_then(|i| self.screens.get(i)).map(|(name, _)| name.clone()).unwrap_or_default(),
            ),
            ("VICTORY_FPS", flag(self.hud)),
            ("VICTORY_AMBIENT", format!("{:.1}", self.ambient)),
            ("LEONUESEN_CAS", format!("{:.1}", self.sharpen)),
            ("LEONUESEN_NIGHT_LIFT", flag(self.night_lift)),
            ("LEONUESEN_GEOMETRY", flag(self.geometry)),
            ("VICTORY_AMBIENT_REFLECT", format!("{:.1}", self.reflect)),
            ("LEONUESEN_CONSOLE", ["auto", "series-s", "series-x"][self.console.min(2)].to_owned()),
            ("LEONUESEN_LSFG", ["0", "2", "3", "4"][self.lsfg.min(3)].to_owned()),
            ("LEONUESEN_PAGING", flag(self.paging)),
            ("LEONUESEN_RT", flag(self.rt)),
            ("LEONUESEN_VRS", flag(self.vrs)),
            ("LEONUESEN_ASYNC_COMPUTE", flag(self.async_compute)),
            ("LEONUESEN_BUFFERS", MEMORY[self.memory.min(2)].to_owned()),
            ("LEONUESEN_UPSCALER", if self.fsr { "fsr" } else { "game" }.to_owned()),
            ("LEONUESEN_UPLOAD", if self.whole_uploads { "whole" } else { "diff" }.to_owned()),
            ("LEONUESEN_FRAMEGEN", ["0", "1", "2", "3", "4"][self.framegen.min(4)].to_owned()),
            ("LEONUESEN_GRAPHICS", ["game", "performance", "maximal"][self.graphics.min(2)].to_owned()),
            ("LEONUESEN_HUD", flag(self.mango)),
            ("LEONUESEN_CUSTOM", flag(self.custom)),
            ("LEONUESEN_LOD", format!("{:.2}", self.lod)),
            ("LEONUESEN_GRASS", format!("{:.1}", self.grass)),
            ("LEONUESEN_CULL", format!("{:.1}", self.cull)),
            ("LEONUESEN_TEXSPEED", format!("{:.0}", self.texspeed)),
            ("LEONUESEN_SSRO", ["1", "2"][self.ssro.min(1)].to_owned()),
            ("LEONUESEN_WATER", ["low", "high"][self.water.min(1)].to_owned()),
            ("LEONUESEN_ANISO", ["4", "8", "16"][self.aniso.min(2)].to_owned()),
            ("LEONUESEN_FPS_LIMIT", FPS_LIMITS[self.fps_limit.min(FPS_LIMITS.len() - 1)].to_owned()),
        ]
    }
}

/// What the menu tells the launcher when it closes.
#[derive(Default)]
struct Outcome {
    changed: Vec<(&'static str, String)>,
    action: Option<&'static str>,
}

struct Menu {
    before: Values,
    now: Values,
    version: String,
    outcome: Rc<RefCell<Outcome>>,
    closing: bool,
    tab: usize,
}

impl Menu {
    fn finish(&mut self, ctx: &egui::Context, action: &'static str) {
        if self.closing {
            return;
        }
        self.closing = true;
        let before = self.before.pairs();
        let mut outcome = self.outcome.borrow_mut();
        outcome.changed = self.now.pairs().into_iter().filter(|pair| !before.contains(pair)).collect();
        outcome.action = Some(action);
        drop(outcome);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(15.0));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
    style.text_styles.insert(TextStyle::Heading, FontId::proportional(24.0));
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.slider_width = 170.0;
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.override_text_color = Some(INK);
    v.panel_fill = PAGE;
    v.window_fill = PAGE;
    v.extreme_bg_color = PAGE;
    v.faint_bg_color = RAISED;
    v.selection.bg_fill = BRAND;
    v.selection.stroke = Stroke::new(1.0, INK);
    v.hyperlink_color = BRAND_HOVER;
    let round = Rounding::same(8.0);
    v.widgets.noninteractive.bg_fill = RAISED;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK_SOFT);
    v.widgets.noninteractive.rounding = round;
    v.widgets.inactive.bg_fill = RAISED_HOVER;
    v.widgets.inactive.weak_bg_fill = RAISED_HOVER;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);
    v.widgets.inactive.rounding = round;
    v.widgets.hovered.bg_fill = LINE;
    v.widgets.hovered.weak_bg_fill = LINE;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, BRAND_HOVER);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, INK);
    v.widgets.hovered.rounding = round;
    v.widgets.active.bg_fill = BRAND;
    v.widgets.active.weak_bg_fill = BRAND;
    v.widgets.active.bg_stroke = Stroke::new(1.0, BRAND_HOVER);
    v.widgets.active.fg_stroke = Stroke::new(1.5, INK);
    v.widgets.active.rounding = round;
    ctx.set_style(style);
}

/// A switch, as in egui's own example of a custom widget.
fn switch(ui: &mut egui::Ui, value: &mut bool) -> egui::Response {
    let size = egui::vec2(46.0, 26.0);
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool(response.id, *value);
        let fill = if *value { BRAND } else { LINE_STRONG };
        let fill = if response.hovered() && !*value { INK_FAINT } else { fill };
        let radius = 0.5 * rect.height();
        ui.painter().rect(rect, radius, fill, Stroke::NONE);
        let x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        ui.painter().circle_filled(egui::pos2(x, rect.center().y), radius - 4.0, INK);
    }
    response
}

/// Two choices side by side; whether the second is chosen.
fn choice(ui: &mut egui::Ui, second: &mut bool, labels: [&str; 2]) {
    ui.spacing_mut().item_spacing.x = 4.0;
    // Right to left: the second first.
    for (index, label) in labels.iter().enumerate().rev() {
        let chosen = *second == (index == 1);
        let text = RichText::new(*label).color(if chosen { INK } else { INK_SOFT });
        let button = egui::Button::new(text)
            .fill(if chosen { BRAND } else { RAISED_HOVER })
            .stroke(Stroke::new(1.0, if chosen { BRAND_HOVER } else { LINE_STRONG }))
            .min_size(egui::vec2(104.0, 30.0));
        if ui.add(button).clicked() {
            *second = index == 1;
        }
    }
}

/// Several choices side by side; `chosen` is the index of the one chosen.
fn choices(ui: &mut egui::Ui, chosen: &mut usize, labels: &[&str]) {
    ui.spacing_mut().item_spacing.x = 4.0;
    // Right to left: the last first.
    for (index, label) in labels.iter().enumerate().rev() {
        let on = *chosen == index;
        let text = RichText::new(*label).color(if on { INK } else { INK_SOFT });
        let button = egui::Button::new(text)
            .fill(if on { BRAND } else { RAISED_HOVER })
            .stroke(Stroke::new(1.0, if on { BRAND_HOVER } else { LINE_STRONG }))
            .min_size(egui::vec2(92.0, 30.0));
        if ui.add(button).clicked() {
            *chosen = index;
        }
    }
}

/// A row: a title with a line below it on the left, the control on the right.
fn row(ui: &mut egui::Ui, title: &str, hint: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(44.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).size(15.5).color(INK));
            ui.label(RichText::new(hint).size(12.0).color(INK_FAINT));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(RAISED)
        .stroke(Stroke::new(1.0, LINE))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(16.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn big_button(text: &str, fill: Color32, ink: Color32, line: Color32) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_owned()).size(15.5).strong().color(ink))
        .fill(fill)
        .stroke(Stroke::new(1.0, line))
        .rounding(Rounding::same(10.0))
        .min_size(egui::vec2(160.0, 42.0))
}

/// The picture's settings, in the F1 menu and in the launcher.
fn picture_rows(ui: &mut egui::Ui, now: &mut Values) {
    // The xmem line (test.12): one choice for the picture; the title's own
    // settings and xmem's preset follow it. The old line's rows that do
    // nothing here (the layer's figures) are gone. Sharpening is back as
    // the layer's own CAS (xmem PR #679, LEONUESEN_CAS).
    ui.label(RichText::new("GRAFIK").size(11.5).strong().color(INK_FAINT));
    row(
        ui,
        "Qualität",
        "Auto wählt nach Grafikkarte · Spiel = das Bild wie im Spiel, nichts gekürzt, schärfere Texturen, stabil · Original = nichts gekürzt, Bildschirmauflösung · Schön = fast wie das Spiel, FSR Qualität · Ausgewogen = weniger Objekte, FSR Balanced · Schnell = am wenigsten, FSR Leistung · Eigene = deine Regler · nach Neustart",
        |ui| choices(ui, &mut now.quality, &["Auto", "Spiel", "Original", "Schön", "Ausgewogen", "Schnell", "Eigene"]),
    );
    if now.quality == 6 {
        // Eigene: the title's own settings, one by one.
        now.custom = true;
        row(ui, "Spielgrafik", "Grundstufe der Objekte und des Grases", |ui| {
            let mut shown = 2 - now.graphics.min(2);
            choices(ui, &mut shown, &["Maximal", "Leistung", "Spiel"]);
            now.graphics = 2 - shown.min(2);
        });
        row(ui, "Sichtweite", "Weniger = mehr fps · Spiel: Ultra", |ui| {
            level(ui, &mut now.lod, &[0.3, 0.4, 0.5, 0.75, 1.0], &["Minimal", "Niedrig", "Mittel", "Hoch", "Ultra"]);
        });
        row(ui, "Gras", "Weniger = mehr fps · Spiel: Hoch", |ui| {
            level(ui, &mut now.grass, &[0.0, 0.2, 0.5, 0.8], &["Aus", "Niedrig", "Mittel", "Hoch"]);
        });
        row(ui, "Objektdichte", "Kleine Objekte · weniger = mehr fps · Spiel: Ultra", |ui| {
            level(ui, &mut now.cull, &[4.0, 2.5, 1.5, 1.0], &["Niedrig", "Mittel", "Hoch", "Ultra"]);
        });
        row(ui, "Textur-Streaming", "Höher = schneller scharf · Spiel: Niedrig", |ui| {
            level(ui, &mut now.texspeed, &[5.0, 10.0, 15.0, 20.0], &["Niedrig", "Mittel", "Hoch", "Ultra"]);
        });
        row(ui, "Wasserspiegelung", "Spiel: Hoch", |ui| choices(ui, &mut now.water, &["Niedrig", "Hoch"]));
        row(ui, "Anisotrope Filterung", "Schärfe schräger Flächen", |ui| choices(ui, &mut now.aniso, &["4x", "8x", "16x"]));
    }
    ui.separator();
    row(ui, "Raytracing", "Das Licht des Spiels statt unserer Schätzung · kostet viel Leistung, eher für RX 9000 · nach Neustart", |ui| {
        switch(ui, &mut now.rt);
    });
    row(ui, "Anzeige", "Fenster bis 1600×900 (verkleinert, weicher) · Vollbild = 1:1, am schärfsten", |ui| {
        choice(ui, &mut now.fullscreen, ["Fenster", "Vollbild"]);
    });
    if now.screens.len() > 1 {
        let labels: Vec<&str> =
            std::iter::once("Auto").chain(now.screens.iter().map(|(_, label)| label.as_str())).collect();
        row(ui, "Monitor", "Auf welchem Bildschirm das Spiel im Vollbild läuft · Auto = Hauptmonitor · nach Neustart", |ui| {
            choices(ui, &mut now.screen, &labels);
        });
    }
    ui.separator();
    row(ui, "Dunkle Bereiche", "Stärke der Lichtschätzung (Raytracing ist aus) · höher = hellere Schatten · nach Neustart", |ui| {
        ui.add(egui::Slider::new(&mut now.ambient, 0.2..=2.0).step_by(0.1).fixed_decimals(1).show_value(true));
    });
    ui.separator();
    row(ui, "Spiegelungen", "Glanz auf Augen und Böden · 0 = wie das Spiel · nach Neustart", |ui| {
        ui.add(egui::Slider::new(&mut now.reflect, 0.0..=1.5).step_by(0.1).fixed_decimals(1).show_value(true));
    });
    ui.separator();
    row(ui, "Nachschärfen", "Schärft das Bild (CAS), das Menü bleibt unberührt · 0 = aus · nach Neustart", |ui| {
        ui.add(egui::Slider::new(&mut now.sharpen, 0.0..=1.0).step_by(0.1).fixed_decimals(1).show_value(true));
    });
    ui.separator();
    row(ui, "FPS-Anzeige", "Steam-Overlay (MangoHud) · im Spiel zusätzlich F3: Messwerte von xmem", |ui| {
        switch(ui, &mut now.mango);
    });
}

/// Tabs side by side over the window's width; `tab` is the one shown.
fn tabs(ui: &mut egui::Ui, tab: &mut usize, labels: &[&str]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let width = (ui.available_width() - 6.0 * (labels.len() as f32 - 1.0)) / labels.len() as f32;
        for (index, label) in labels.iter().enumerate() {
            let on = *tab == index;
            let text = RichText::new(*label).size(15.0).strong().color(if on { INK } else { INK_SOFT });
            let button = egui::Button::new(text)
                .fill(if on { BRAND } else { RAISED })
                .stroke(Stroke::new(1.0, if on { BRAND_HOVER } else { LINE }))
                .rounding(Rounding::same(10.0))
                .min_size(egui::vec2(width, 38.0));
            if ui.add(button).clicked() {
                *tab = index;
            }
        }
    });
    ui.add_space(4.0);
}

/// The settings of speed (the xmem line).
fn performance_rows(ui: &mut egui::Ui, now: &mut Values) {
    ui.label(RichText::new("LEISTUNG").size(11.5).strong().color(INK_FAINT));
    row(ui, "Konsolenprofil", "Auto: Series X ab 12 GB VRAM, sonst Series S · Series S = mehr fps auf 8-GB-Karten · Series X = schärfer · nach Neustart", |ui| {
        choices(ui, &mut now.console, &["Auto", "Series S", "Series X"]);
    });
    ui.separator();
    row(ui, "Frame-Generierung", "AMD FSR 2x · Series X: mit FSR 4 · Series S: experimentell · nach Neustart", |ui| {
        choices(ui, &mut now.framegen, &["Aus", "2x"]);
    });
    ui.separator();
    row(ui, "Lossless Scaling FG", "Deine Lossless-Scaling-Kopie über lsfg-vk (muss installiert sein) · statt AMD-Frame-Gen · nach Neustart", |ui| {
        choices(ui, &mut now.lsfg, &["Aus", "2x", "3x", "4x"]);
    });
    ui.separator();
    row(ui, "Bildratenbegrenzung", "Gleichmäßigere Bilder (Frame-Gen mitgezählt) · Auto = nach Karte (RX 9000: 60 mit Frame-Gen ×2 = 30 nativ) · Aus = so schnell es geht · nach Neustart", |ui| {
        choices(ui, &mut now.fps_limit, &["Auto", "Aus", "20", "24", "30", "60"]);
    });
    ui.add_space(6.0);
    ui.label(RichText::new("EXPERIMENTE").size(11.5).strong().color(INK_FAINT));
    row(ui, "Speicher-Tuning", "Weniger Hin und Her zwischen RAM und Karte, Umräumen in kleinen Stücken (gegen Hänger) · nach Neustart", |ui| {
        switch(ui, &mut now.paging);
    });
    ui.separator();
    row(ui, "VRS", "Variable Rate Shading des Spiels: gröber schattieren, wo man es kaum sieht · nach Neustart", |ui| {
        switch(ui, &mut now.vrs);
    });
    ui.separator();
    row(ui, "Async Compute", "Rechenarbeit des Spiels parallel zur Grafik · bei Bildfehlern aus · nach Neustart", |ui| {
        switch(ui, &mut now.async_compute);
    });
    ui.separator();
    row(ui, "Geometrie auf der Karte", "Die Modelle der Welt einmal in den Grafikspeicher kopiert statt jedes Bild über den Bus gelesen · braucht bis 1 GB VRAM · nach Neustart", |ui| {
        switch(ui, &mut now.geometry);
    });
    ui.separator();
    row(ui, "Nachts hellere Schatten", "Nur nachts: mehr Licht im Schatten, die dunkelsten Töne leicht angehoben · nach Neustart", |ui| {
        switch(ui, &mut now.night_lift);
    });
}

/// The header of every window: the name and the version.
fn header(ui: &mut egui::Ui, version: &str, line: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Leonuesen").size(26.0).strong().color(INK));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(version).size(12.0).color(INK_FAINT));
        });
    });
    ui.label(RichText::new(line).size(13.0).color(INK_SOFT));
    ui.add_space(6.0);
}

impl eframe::App for Menu {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::F1)) {
            self.finish(ctx, "back");
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            // The window's own close button: back to the game, with what was changed.
            let before = self.before.pairs();
            let mut outcome = self.outcome.borrow_mut();
            outcome.changed = self.now.pairs().into_iter().filter(|pair| !before.contains(pair)).collect();
            outcome.action = Some("back");
            self.closing = true;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(PAGE).inner_margin(egui::Margin::same(22.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Leonuesen").size(26.0).strong().color(INK));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(&self.version).size(12.0).color(INK_FAINT));
                    });
                });
                ui.label(
                    RichText::new("Einstellungen · Das Spiel läuft im Hintergrund weiter.  (F1 / Esc: zurück)")
                        .size(13.0)
                        .color(INK_SOFT),
                );
                ui.add_space(6.0);

                let mut measure = false;
                tabs(ui, &mut self.tab, &["Grafik", "Leistung"]);
                let now = &mut self.now;
                if self.tab == 0 {
                    // Scrolls when the single settings are open (test.28: the
                    // buttons below were out of reach).
                    let room = (ui.available_height() - 80.0).max(200.0);
                    egui::ScrollArea::vertical()
                        .max_height(room)
                        .auto_shrink([false, true])
                        .show(ui, |ui| card(ui, |ui| picture_rows(ui, now)));
                } else {
                card(ui, |ui| {
                    performance_rows(ui, now);
                    ui.separator();
                    row(ui, "Messlauf", "Einmal neu mit Zeitmessung (langsamer) · das Log zeigt, wohin die Zeit geht", |ui| {
                        let button = egui::Button::new(RichText::new("Debug").size(13.5).color(INK))
                            .fill(RAISED_HOVER)
                            .stroke(Stroke::new(1.0, LINE))
                            .rounding(Rounding::same(8.0))
                            .min_size(egui::vec2(96.0, 30.0));
                        if ui.add(button).clicked() {
                            measure = true;
                        }
                    });
                });
                }
                if measure {
                    self.finish(ctx, "measure");
                }

                ui.add_space(4.0);
                let changed = self.now.needs_restart(&self.before);
                if changed {
                    egui::Frame::none()
                        .fill(Color32::from_rgba_unmultiplied(0xE2, 0xB8, 0x6B, 0x1F))
                        .stroke(Stroke::new(1.0, WARN))
                        .rounding(Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 8.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Änderungen wirken nach „Neu starten“ – das Spiel startet dann mit ihnen neu.")
                                    .size(13.0)
                                    .color(WARN),
                            );
                        });
                } else if self.now != self.before {
                    ui.label(
                        RichText::new("Die Grafik-Regler wirken sofort, wenn du zurück im Spiel bist.")
                            .size(13.0)
                            .color(GO),
                    );
                } else {
                    ui.label(
                        RichText::new("Grafik-Regler wirken sofort, die übrigen Einstellungen nach „Neu starten“.")
                            .size(13.0)
                            .color(INK_FAINT),
                    );
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(big_button("Zurück zum Spiel", BRAND, INK, BRAND_HOVER)).clicked() {
                        self.finish(ctx, "back");
                    }
                    let restart = if changed { "Neu starten ✔" } else { "Neu starten" };
                    if ui.add(big_button(restart, GO, GO_INK, GO_HOVER)).clicked() {
                        self.finish(ctx, "restart");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let quit = big_button("Beenden", RAISED_HOVER, BAD, BAD).min_size(egui::vec2(110.0, 42.0));
                        if ui.add(quit).clicked() {
                            self.finish(ctx, "quit");
                        }
                    });
                });
            });
    }
}

/// The window before the game ([`main`]'s `--launcher`).
struct Launcher {
    before: Values,
    now: Values,
    version: String,
    game_dir: String,
    title_exe: String,
    shaders_current: bool,
    update: String,
    /// The card the launcher found, and what Auto makes of it (test.12).
    card: String,
    profile: String,
    diag: bool,
    outcome: Rc<RefCell<Outcome>>,
    closing: bool,
    tab: usize,
}

impl Launcher {
    fn finish(&mut self, ctx: &egui::Context, action: &'static str) {
        if self.closing {
            return;
        }
        self.closing = true;
        let before = self.before.pairs();
        let mut outcome = self.outcome.borrow_mut();
        outcome.changed = self.now.pairs().into_iter().filter(|pair| !before.contains(pair)).collect();
        outcome.action = Some(action);
        drop(outcome);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// The last part of a path, or all of it.
fn file_name(path: &str) -> &str {
    path.rsplit('/').find(|part| !part.is_empty()).unwrap_or(path)
}

/// A small button of the launcher's.
fn small_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_owned()).size(13.5).color(INK))
        .fill(RAISED_HOVER)
        .stroke(Stroke::new(1.0, LINE))
        .rounding(Rounding::same(8.0))
        .min_size(egui::vec2(96.0, 30.0))
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            // The window's own close button: nothing starts, what was changed is kept.
            let before = self.before.pairs();
            let mut outcome = self.outcome.borrow_mut();
            outcome.changed = self.now.pairs().into_iter().filter(|pair| !before.contains(pair)).collect();
            outcome.action = Some("quit");
            self.closing = true;
        }
        let ready = !self.game_dir.is_empty();
        if ready && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.finish(ctx, "play");
        }
        egui::TopBottomPanel::bottom("start")
            .frame(egui::Frame::none().fill(PAGE).inner_margin(egui::Margin::symmetric(22.0, 14.0)))
            .show(ctx, |ui| {
                let hint = if !ready {
                    "Zuerst den Ordner mit deinen Spieldateien wählen."
                } else if self.diag {
                    "Debug: einmal mit Zeitmessung (Diagnose-Build, langsamer) · das Master-Log zeigt, wohin die Zeit geht."
                } else {
                    "Diese Version hat keinen Diagnose-Build: Debug geht nicht."
                };
                ui.label(RichText::new(hint).size(12.5).color(INK_FAINT));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(ready, big_button("▶  Spielen", GO, GO_INK, GO_HOVER)).clicked() {
                        self.finish(ctx, "play");
                    }
                    if ui.add_enabled(ready && self.diag, big_button("Debug", BRAND, INK, BRAND_HOVER)).clicked() {
                        self.finish(ctx, "measure");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let quit = big_button("Beenden", RAISED_HOVER, BAD, BAD).min_size(egui::vec2(110.0, 42.0));
                        if ui.add(quit).clicked() {
                            self.finish(ctx, "quit");
                        }
                        if ui.add(small_button("Logs").min_size(egui::vec2(80.0, 42.0))).clicked() {
                            self.finish(ctx, "logs");
                        }
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(PAGE).inner_margin(egui::Margin::same(22.0)))
            .show(ctx, |ui| {
                header(ui, &self.version, "Start · Einstellungen vor dem Spiel. Im Spiel öffnet F1 das Menü.");
                let mut action = None;
                if !self.update.is_empty() {
                    egui::Frame::none()
                        .fill(Color32::from_rgba_unmultiplied(0x3D, 0x63, 0xE6, 0x26))
                        .stroke(Stroke::new(1.0, BRAND_HOVER))
                        .rounding(Rounding::same(12.0))
                        .inner_margin(egui::Margin::symmetric(16.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            row(
                                ui,
                                &format!("Update verfügbar: {}", self.update),
                                "Einstellungen, Spielstände und Logs bleiben erhalten · danach startet Leonuesen neu",
                                |ui| {
                                    if ui.add(big_button("Aktualisieren", BRAND, INK, BRAND_HOVER)).clicked() {
                                        action = Some("update");
                                    }
                                },
                            );
                        });
                    ui.add_space(4.0);
                }
                tabs(ui, &mut self.tab, &["Start", "Grafik", "Leistung"]);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.tab {
                    0 => {
                        if !self.card.is_empty() {
                            card(ui, |ui| {
                                ui.label(RichText::new("DEIN SYSTEM").size(11.5).strong().color(INK_FAINT));
                                row(ui, "Grafikkarte erkannt", &self.card, |_| {});
                                ui.separator();
                                row(ui, "Profil", &self.profile, |_| {});
                            });
                            ui.add_space(6.0);
                        }
                        card(ui, |ui| {
                            ui.label(RichText::new("SPIEL").size(11.5).strong().color(INK_FAINT));
                            let folder = if ready { self.game_dir.as_str() } else { "noch nicht gewählt" };
                            row(ui, "Spielordner", folder, |ui| {
                                let text = if ready { "Ändern …" } else { "Wählen …" };
                                if ui.add(small_button(text)).clicked() {
                                    action = Some("folder");
                                }
                            });
                            if !self.title_exe.is_empty() {
                                ui.separator();
                                row(ui, "Programm", file_name(&self.title_exe), |_| {});
                            }
                            ui.separator();
                            let (state, color) = if self.shaders_current {
                                ("aktuell", GO)
                            } else {
                                ("wird vor dem Start übersetzt", WARN)
                            };
                            row(
                                ui,
                                "Shader-Cache",
                                "einmalig nach einem Update oder neuen Spieldateien, das dauert einige Minuten",
                                |ui| {
                                    ui.label(RichText::new(state).size(13.5).color(color));
                                },
                            );
                        });
                        ui.label(
                            RichText::new(
                                "Grafik und Leistung stellst du in den Reitern oben ein; im Spiel öffnet F1 dieselben Regler.",
                            )
                            .size(12.5)
                            .color(INK_FAINT),
                        );
                    }
                    1 => {
                        card(ui, |ui| picture_rows(ui, &mut self.now));
                        ui.label(
                            RichText::new("Weitere Grafik-Regler, mit denen du Effekte für mehr fps verringern kannst, kommen hier dazu.")
                                .size(12.5)
                                .color(INK_FAINT),
                        );
                    }
                    _ => {
                        card(ui, |ui| performance_rows(ui, &mut self.now));
                        ui.label(
                            RichText::new("Diese Einstellungen gelten ab dem nächsten Start; im Spiel stehen sie auch im F1-Menü.")
                                .size(12.5)
                                .color(INK_FAINT),
                        );
                    }
                });
                if let Some(action) = action {
                    self.finish(ctx, action);
                }
            });
    }
}

/// A window for the launcher's long steps ([`main`]'s `--progress`).
struct Progress {
    file: std::path::PathBuf,
    label: String,
    note: String,
    version: String,
    bytes: bool,
    started: std::time::Instant,
    looked: Option<std::time::Instant>,
    /// Done, total and seconds as last read.
    state: Option<(u64, u64, u64)>,
    /// The done count last seen to move, and when.
    moved: (u64, std::time::Instant),
}

/// Seconds as minutes and seconds: 75 -> "1:15".
fn mmss(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl Progress {
    fn look(&mut self) {
        let due = self.looked.is_none_or(|at| at.elapsed() >= std::time::Duration::from_millis(500));
        if !due {
            return;
        }
        self.looked = Some(std::time::Instant::now());
        let Ok(text) = std::fs::read_to_string(&self.file) else {
            return;
        };
        let mut words = text.split_whitespace();
        let _phase = words.next();
        let numbers: Vec<u64> = words.take(3).filter_map(|w| w.parse().ok()).collect();
        if let &[done, total, seconds] = numbers.as_slice() {
            if done != self.moved.0 {
                self.moved = (done, std::time::Instant::now());
            }
            self.state = Some((done, total, seconds));
        }
    }

    fn amount(&self, n: u64) -> String {
        if self.bytes {
            format!("{:.0} MB", n as f64 / 1e6)
        } else {
            n.to_string()
        }
    }
}

impl eframe::App for Progress {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.look();
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(PAGE).inner_margin(egui::Margin::same(22.0)))
            .show(ctx, |ui| {
                header(ui, &self.version, "Vorbereitung");
                card(ui, |ui| {
                    ui.label(RichText::new(&self.label).size(16.5).strong().color(INK));
                    ui.add_space(4.0);
                    match self.state {
                        Some((done, total, seconds)) if total > 0 => {
                            let share = (done as f32 / total as f32).clamp(0.0, 1.0);
                            ui.add(egui::ProgressBar::new(share).show_percentage().fill(BRAND));
                            let mut line = format!("{} von {} · {}", self.amount(done), self.amount(total), mmss(seconds));
                            if done > 0 && seconds > 0 && done < total {
                                line += &format!(" · noch etwa {}", mmss((total - done) * seconds / done));
                            }
                            ui.label(RichText::new(line).size(13.0).color(INK_SOFT));
                            let still = self.moved.1.elapsed().as_secs();
                            if still >= 90 && done < total {
                                ui.label(
                                    RichText::new(format!(
                                        "Ein großer Schritt braucht gerade länger ({}) – bitte nicht abbrechen.",
                                        mmss(still)
                                    ))
                                    .size(13.0)
                                    .color(WARN),
                                );
                            }
                        }
                        _ => {
                            ui.add(egui::ProgressBar::new(0.0).animate(true).fill(BRAND));
                            ui.label(
                                RichText::new(format!("startet … {}", mmss(self.started.elapsed().as_secs())))
                                    .size(13.0)
                                    .color(INK_SOFT),
                            );
                        }
                    }
                });
                if !self.note.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(&self.note).size(12.5).color(INK_FAINT));
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let mut version = String::new();
    let mut values = Vec::new();
    let (mut launcher, mut progress, mut label, mut note, mut bytes) = (false, None, String::new(), String::new(), false);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" => version = args.next().unwrap_or_default(),
            "--launcher" => launcher = true,
            "--progress" => progress = args.next(),
            "--label" => label = args.next().unwrap_or_default(),
            "--note" => note = args.next().unwrap_or_default(),
            "--bytes" => bytes = true,
            _ => {
                if let Some((key, value)) = arg.split_once('=') {
                    values.push((key.to_owned(), value.to_owned()));
                }
            }
        }
    }
    if let Some(file) = progress {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Leonuesen – Vorbereitung")
                .with_app_id("leonuesen-menu")
                .with_inner_size([600.0, 300.0])
                .with_min_inner_size([480.0, 260.0]),
            centered: true,
            ..Default::default()
        };
        let now = std::time::Instant::now();
        return eframe::run_native(
            "leonuesen-progress",
            options,
            Box::new(move |cc| {
                theme(&cc.egui_ctx);
                Ok(Box::new(Progress {
                    file: file.into(),
                    label,
                    note,
                    version,
                    bytes,
                    started: now,
                    looked: None,
                    state: None,
                    moved: (0, now),
                }))
            }),
        );
    }
    let get = |key: &str| values.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()).unwrap_or_default();
    let before = Values::from_args(&values);
    let outcome = Rc::new(RefCell::new(Outcome::default()));
    let shared = outcome.clone();
    if launcher {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Leonuesen – Start")
                .with_app_id("leonuesen-menu")
                .with_inner_size([700.0, 760.0])
                .with_min_inner_size([640.0, 600.0]),
            centered: true,
            ..Default::default()
        };
        let (game_dir, title_exe, update) = (get("GAME_DIR"), get("TITLE_EXE"), get("UPDATE"));
        let (card, profile) = (get("CARD"), get("PROFILE"));
        let (shaders_current, diag) = (get("SHADERS") == "current", get("DIAG") != "0");
        eframe::run_native(
            "leonuesen-launcher",
            options,
            Box::new(move |cc| {
                theme(&cc.egui_ctx);
                Ok(Box::new(Launcher {
                    now: before.clone(),
                    before,
                    version,
                    game_dir,
                    title_exe,
                    shaders_current,
                    update,
                    card,
                    profile,
                    diag,
                    outcome: shared,
                    closing: false,
                    tab: 0,
                }))
            }),
        )?;
    } else {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("Leonuesen – Einstellungen")
                .with_app_id("leonuesen-menu")
                .with_inner_size([680.0, 760.0])
                .with_min_inner_size([640.0, 720.0])
                .with_always_on_top(),
            centered: true,
            ..Default::default()
        };
        eframe::run_native(
            "leonuesen-menu",
            options,
            Box::new(move |cc| {
                theme(&cc.egui_ctx);
                Ok(Box::new(Menu {
                    now: before.clone(),
                    before,
                    version,
                    outcome: shared,
                    closing: false,
                    tab: 0,
                }))
            }),
        )?;
    }
    let outcome = outcome.borrow();
    for (key, value) in &outcome.changed {
        println!("set {key}={value}");
    }
    let fallback = if launcher { "quit" } else { "back" };
    println!("action {}", outcome.action.unwrap_or(fallback));
    Ok(())
}
