use std::collections::HashMap;
use std::sync::mpsc;

use eframe::egui;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};

/// Global hotkeys
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    /// Ctrl+D — price check
    PriceCheck,
    /// Ctrl+Q — map check
    MapCheck,
}

/// All registered hotkeys and the actions they trigger.
/// Add a new entry here to bind another hotkey.
const HOTKEYS: &[(Modifiers, Code, HotkeyAction)] = &[
    (Modifiers::CONTROL, Code::KeyD, HotkeyAction::PriceCheck),
    (Modifiers::CONTROL, Code::KeyQ, HotkeyAction::MapCheck),
];

pub fn spawn_listener(ctx: egui::Context) -> (mpsc::Receiver<HotkeyAction>, Option<String>) {
    let (tx, rx) = mpsc::channel();

    let setup = || -> Result<(GlobalHotKeyManager, HashMap<u32, HotkeyAction>), String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
        let mut actions = HashMap::with_capacity(HOTKEYS.len());
        for &(mods, code, action) in HOTKEYS {
            let hotkey = HotKey::new(Some(mods), code);
            manager
                .register(hotkey)
                .map_err(|e| format!("{hotkey}: {e}"))?;
            actions.insert(hotkey.id(), action);
        }
        Ok((manager, actions))
    };

    let mut register_error = None;
    let (manager, actions) = match setup() {
        Ok(ok) => (Some(ok.0), ok.1),
        Err(e) => {
            register_error = Some(format!("cannot register hotkey: {e}"));
            (None, HashMap::new())
        }
    };

    std::thread::spawn(move || {
        let _manager = manager;
        let receiver = GlobalHotKeyEvent::receiver();
        while let Ok(event) = receiver.recv() {
            if event.state != HotKeyState::Pressed {
                continue;
            }

            // Dispatch by the id of the hotkey that fired.
            let Some(&action) = actions.get(&event.id) else {
                continue;
            };

            if tx.send(action).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });

    (rx, register_error)
}
