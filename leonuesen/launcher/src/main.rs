//! Leonuesen larp launcher window. Started by AppRun with the card, paths and version in the
//! environment; writes larp.conf and larp-settings.ini.
//!
//! Exit codes: 0 = start the game, 3 = closed without starting, anything else = AppRun falls
//! back to its kdialog menu (for example 2 when no window could be opened).

mod app;
mod backup;
mod conf;
mod pad;
mod sys;
mod theme;
mod update;

use eframe::egui;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

fn main() {
    if std::env::args().any(|a| a == "--version") {
        println!("leonuesen-launcher {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let ctx = sys::Ctx::from_env();
    let exit = Arc::new(AtomicI32::new(app::EXIT_QUIT));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Leonuesen larp")
            .with_app_id("leonuesen-larp")
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([860.0, 560.0])
            .with_icon(theme::icon_data()),
        ..Default::default()
    };
    let e = exit.clone();
    let r = eframe::run_native("Leonuesen larp", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, ctx, e)))));
    match r {
        Ok(()) => std::process::exit(exit.load(Ordering::SeqCst)),
        Err(err) => {
            eprintln!("leonuesen-launcher: kein Fenster ({err})");
            std::process::exit(2);
        }
    }
}
