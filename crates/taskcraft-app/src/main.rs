//! `taskcraft`: Standalone binary entrypoint for TaskCraft Workstation.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use clap::Parser;
use craft_biz_ui::shell;
use eframe::egui;
use std::path::PathBuf;
use taskcraft_app::{default_db, smoke_menus, TaskCraftApp};

#[derive(Parser, Debug)]
#[command(
    name = "taskcraft-app",
    version,
    about = "Desktop UI for TaskCraft issue tracker"
)]
struct Cli {
    /// Database file path.
    #[arg(long)]
    db: Option<PathBuf>,
    /// Smoke test: verify startup, tool catalogue, and exit immediately.
    #[arg(long)]
    smoke: bool,
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke") {
        if let Err(e) = smoke_menus() {
            eprintln!("smoke: menu: {e}");
            std::process::exit(1);
        }
        println!("smoke: ok (taskcraft-app)");
        return Ok(());
    }

    let cli = Cli::parse();
    if cli.smoke {
        if let Err(e) = smoke_menus() {
            eprintln!("smoke: menu: {e}");
            std::process::exit(1);
        }
        println!("smoke: ok (taskcraft-app)");
        return Ok(());
    }

    let db_path = cli.db.unwrap_or_else(default_db);
    let app = match TaskCraftApp::open(db_path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 550.0])
            .with_title("TaskCraft Workstation"),
        ..Default::default()
    };

    eframe::run_native(
        "TaskCraft",
        native_options,
        Box::new(move |cc| {
            shell::install(&cc.egui_ctx, app.settings());
            Ok(Box::new(app))
        }),
    )
}
