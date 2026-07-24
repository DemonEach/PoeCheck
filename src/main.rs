use std::sync::mpsc;
use std::time::Instant;

use eframe::egui;

mod hotkeys;

use hotkeys::HotkeyAction;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "poecheck",
        options,
        Box::new(|cc| Ok(Box::new(PoecheckApp::new(cc)))),
    )
}

struct PoecheckApp {
    hotkey_rx: mpsc::Receiver<HotkeyAction>,
    hotkey_error: Option<String>,
    price_checks: u32,
    map_checks: u32,
    last_trigger: Option<Instant>,
}

impl PoecheckApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // egui closes the window on Ctrl+Q by default (quit_shortcuts) —
        // disable it, we use Ctrl+Q for the map check hotkey instead.
        cc.egui_ctx.options_mut(|o| o.quit_shortcuts.clear());

        let (hotkey_rx, hotkey_error) = hotkeys::spawn_listener(cc.egui_ctx.clone());
        Self {
            hotkey_rx,
            hotkey_error,
            price_checks: 0,
            map_checks: 0,
            last_trigger: None,
        }
    }

    fn handle_hotkey(&mut self, action: HotkeyAction) {
        match action {
            HotkeyAction::PriceCheck => {
                self.price_checks += 1;
            }
            HotkeyAction::MapCheck => {
                self.map_checks += 1;
            }
        }
        self.last_trigger = Some(Instant::now());
    }
}

impl eframe::App for PoecheckApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        while let Ok(action) = self.hotkey_rx.try_recv() {
            self.handle_hotkey(action);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("poecheck");
            ui.separator();

            ui.label("Hotkeys: Ctrl+D — price check, Ctrl+Q — map check");
            match &self.hotkey_error {
                Some(err) => {
                    ui.colored_label(egui::Color32::RED, err);
                }
                None => {
                    ui.colored_label(egui::Color32::GREEN, "hotkeys registered");
                }
            }

            ui.label(format!("Price checks: {}", self.price_checks));
            ui.label(format!("Map checks: {}", self.map_checks));
            if let Some(t) = self.last_trigger {
                ui.label(format!("Last: {:.1?} ago", t.elapsed()));
            }
        });
    }
}
