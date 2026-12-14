//! Look: the icon's colours (dark violet, cyan to violet), system fonts when there are, big touch
//! and controller friendly controls, and a few drawing helpers.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Pos2, Rect, Response, RichText,
    Sense, Shadow, Stroke, StrokeKind, TextStyle, Ui, Vec2,
};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x14, 0x12, 0x1c);
pub const PANEL: Color32 = Color32::from_rgb(0x1b, 0x19, 0x26);
pub const CARD: Color32 = Color32::from_rgb(0x22, 0x1f, 0x30);
pub const CARD_HI: Color32 = Color32::from_rgb(0x2c, 0x28, 0x3e);
pub const LINE: Color32 = Color32::from_rgb(0x37, 0x32, 0x4d);
pub const TEXT: Color32 = Color32::from_rgb(0xec, 0xea, 0xf4);
pub const DIM: Color32 = Color32::from_rgb(0x9c, 0x97, 0xb3);
pub const CYAN: Color32 = Color32::from_rgb(0x3c, 0xd2, 0xff);
pub const VIOLET: Color32 = Color32::from_rgb(0x7a, 0x3c, 0xff);
pub const GOOD: Color32 = Color32::from_rgb(0x4a, 0xde, 0x80);
pub const WARN: Color32 = Color32::from_rgb(0xfb, 0xbf, 0x24);
pub const BAD: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

fn first_file(candidates: &[&str]) -> Option<Vec<u8>> {
    candidates.iter().find_map(|p| std::fs::read(p).ok())
}

/// Noto Sans (SteamOS, Plasma) or DejaVu when present; egui's own fonts stay as fallback
/// (umlauts, symbols, emoji).
pub fn fonts(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let regular = first_file(&[
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]);
    let boldf = first_file(&[
        "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/TTF/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ]);
    let defaults = f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(b) = regular {
        f.font_data.insert("sys".into(), Arc::new(FontData::from_owned(b)));
        f.families.entry(FontFamily::Proportional).or_default().insert(0, "sys".into());
    }
    let mut bold_family = defaults;
    if let Some(b) = boldf {
        f.font_data.insert("sys-bold".into(), Arc::new(FontData::from_owned(b)));
        bold_family.insert(0, "sys-bold".into());
    } else if f.font_data.contains_key("sys") {
        bold_family.insert(0, "sys".into());
    }
    f.families.insert(bold(), bold_family);
    ctx.set_fonts(f);
}

pub fn style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.text_styles = [
            (TextStyle::Heading, FontId::new(26.0, bold())),
            (TextStyle::Body, FontId::new(16.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(16.5, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(14.0, FontFamily::Monospace)),
        ]
        .into();
        s.spacing.item_spacing = Vec2::new(10.0, 10.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        s.spacing.interact_size = Vec2::new(40.0, 34.0);
        s.spacing.icon_width = 22.0;
        s.spacing.icon_width_inner = 12.0;
        let v = &mut s.visuals;
        v.dark_mode = true;
        v.override_text_color = Some(TEXT);
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0, LINE);
        v.window_corner_radius = CornerRadius::same(16);
        v.window_shadow = Shadow { offset: [0, 8], blur: 32, spread: 0, color: Color32::from_black_alpha(160) };
        v.extreme_bg_color = Color32::from_rgb(0x10, 0x0e, 0x17);
        v.faint_bg_color = CARD;
        v.hyperlink_color = CYAN;
        v.warn_fg_color = WARN;
        v.error_fg_color = BAD;
        v.selection.bg_fill = Color32::from_rgb(0x5b, 0x35, 0xc9);
        v.selection.stroke = Stroke::new(1.5, Color32::WHITE);
        let r = CornerRadius::same(10);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = CARD;
        w.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        w.inactive.bg_fill = CARD_HI;
        w.inactive.weak_bg_fill = CARD_HI;
        w.inactive.bg_stroke = Stroke::new(1.0, LINE);
        w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        w.hovered.bg_fill = Color32::from_rgb(0x38, 0x32, 0x52);
        w.hovered.weak_bg_fill = Color32::from_rgb(0x38, 0x32, 0x52);
        w.hovered.bg_stroke = Stroke::new(1.5, Color32::from_rgb(0x8a, 0x7c, 0xc8));
        w.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        // also the keyboard / controller focus: a clear cyan frame
        w.active.bg_fill = Color32::from_rgb(0x3a, 0x30, 0x60);
        w.active.weak_bg_fill = Color32::from_rgb(0x3a, 0x30, 0x60);
        w.active.bg_stroke = Stroke::new(2.5, CYAN);
        w.active.fg_stroke = Stroke::new(2.0, Color32::WHITE);
        w.open = w.active;
        for x in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            x.corner_radius = r;
        }
        w.hovered.expansion = 1.0;
        w.active.expansion = 1.5;
    });
}

/// A rounded box with an optional title.
pub fn card<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.label(RichText::new(title).font(FontId::new(19.0, bold())).color(Color32::WHITE));
                ui.add_space(4.0);
            }
            add(ui)
        })
        .inner
}

pub fn hint(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(DIM).size(14.0));
}

/// Choices side by side; returns true when the choice changed. Each is focusable (controller).
pub fn segmented(ui: &mut Ui, current: &mut String, options: &[(&str, &str)]) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (value, label) in options {
            let sel = current == value;
            let text = if sel { RichText::new(*label).color(Color32::WHITE).strong() } else { RichText::new(*label) };
            let r = ui.add(egui::Button::selectable(sel, text).min_size(Vec2::new(64.0, 38.0)));
            ring(ui, &r);
            if r.clicked() && !sel {
                *current = value.to_string();
                changed = true;
            }
        }
    });
    changed
}

/// A switch with a label and a hint below; returns true when changed.
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str, help: &str) -> bool {
    let r = ui.checkbox(on, RichText::new(label));
    ring(ui, &r);
    if !help.is_empty() {
        egui::Frame::new().inner_margin(Margin { left: 32, right: 0, top: -6, bottom: 2 }).show(ui, |ui| {
            hint(ui, help);
        });
    }
    r.changed()
}

/// Keeps the controller's focus on screen.
pub fn follow_focus(r: &Response) {
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
}

/// A clear cyan frame around the focused widget (keyboard, controller), and keeps it on screen.
pub fn ring(ui: &Ui, r: &Response) {
    follow_focus(r);
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect.expand(3.0), CornerRadius::same(12), Stroke::new(2.5, CYAN), StrokeKind::Outside);
    }
}

pub fn big_button(ui: &mut Ui, text: &str, fill: Color32, size: Vec2) -> Response {
    let r = ui.add(
        egui::Button::new(RichText::new(text).font(FontId::new(22.0, bold())).color(Color32::WHITE))
            .fill(fill)
            .min_size(size)
            .corner_radius(CornerRadius::same(14)),
    );
    ring(ui, &r);
    r
}

pub fn button(ui: &mut Ui, text: &str) -> Response {
    let r = ui.add(egui::Button::new(text).min_size(Vec2::new(0.0, 36.0)));
    ring(ui, &r);
    r
}

/// A status line: coloured dot, label, detail.
pub fn status(ui: &mut Ui, ok: Option<bool>, label: &str, detail: &str) {
    ui.horizontal(|ui| {
        let c = match ok {
            Some(true) => GOOD,
            Some(false) => BAD,
            None => DIM,
        };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(12.0, 20.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 5.0, c);
        ui.label(RichText::new(label).strong());
        ui.label(RichText::new(detail).color(DIM));
    });
}

pub fn chip(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .stroke(Stroke::new(1.0, color.gamma_multiply(0.7)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(color).size(14.0));
        });
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// The icon: a cyan-to-violet ring with an L.
pub fn logo(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same((size * 0.19) as u8), Color32::from_rgb(0x1e, 0x1b, 0x2b));
    let c = rect.center();
    let r = size * 0.33;
    let n = 72;
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        // the gradient runs from top left (cyan) to bottom right (violet)
        let t = ((a0 - std::f32::consts::FRAC_PI_4 * 5.0).cos() * -0.5 + 0.5).clamp(0.0, 1.0);
        let pt = |a: f32| Pos2::new(c.x + r * a.cos(), c.y + r * a.sin());
        p.line_segment([pt(a0), pt(a1)], Stroke::new(size * 0.055, lerp(CYAN, VIOLET, t)));
    }
    let s = size / 256.0;
    let w = Stroke::new(22.0 * s, Color32::WHITE);
    let o = rect.min;
    let q = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
    p.line_segment([q(96.0, 76.0), q(96.0, 180.0)], w);
    p.line_segment([q(96.0, 180.0), q(164.0, 180.0)], w);
    p.circle_filled(q(96.0, 76.0), 11.0 * s, Color32::WHITE);
    p.circle_filled(q(96.0, 180.0), 11.0 * s, Color32::WHITE);
    p.circle_filled(q(164.0, 180.0), 11.0 * s, Color32::WHITE);
}

/// A thin cyan-to-violet bar (header accent).
pub fn accent_bar(ui: &mut Ui, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let n = 48;
    for i in 0..n {
        let x0 = rect.left() + rect.width() * i as f32 / n as f32;
        let x1 = rect.left() + rect.width() * (i + 1) as f32 / n as f32 + 0.5;
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(x0, rect.top()), Pos2::new(x1, rect.bottom())),
            0.0,
            lerp(CYAN, VIOLET, i as f32 / n as f32),
        );
    }
}

/// The window icon, drawn the same way (64×64 RGBA).
pub fn icon_data() -> egui::IconData {
    let n = 64usize;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let i = (y * n + x) * 4;
            let mut col = [0x1e, 0x1b, 0x2b, 255u8];
            let (dx, dy) = (fx - 32.0, fy - 32.0);
            let d = (dx * dx + dy * dy).sqrt();
            if (d - 21.0).abs() < 2.0 {
                let t = ((fx + fy) / 128.0).clamp(0.0, 1.0);
                let c = lerp(CYAN, VIOLET, t);
                col = [c.r(), c.g(), c.b(), 255];
            }
            let in_l = (fx > 21.0 && fx < 27.0 && fy > 17.0 && fy < 48.0) || (fx > 21.0 && fx < 44.0 && fy > 42.0 && fy < 48.0);
            if in_l {
                col = [255, 255, 255, 255];
            }
            // rounded corners
            let cx = fx.clamp(12.0, 52.0);
            let cy = fy.clamp(12.0, 52.0);
            if ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt() > 12.0 {
                col[3] = 0;
            }
            rgba[i..i + 4].copy_from_slice(&col);
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}
