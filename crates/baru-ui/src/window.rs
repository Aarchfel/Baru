use slint::ComponentHandle;

use crate::{MainWindow, WindowActions};

pub fn bind(window: &MainWindow) {
    let actions = window.global::<WindowActions>();

    let weak = window.as_weak();
    actions.on_minimize(move || {
        if let Some(window) = weak.upgrade() {
            window.window().set_minimized(true);
        }
    });

    let weak = window.as_weak();
    actions.on_toggle_maximize(move || {
        if let Some(window) = weak.upgrade() {
            let handle = window.window();
            handle.set_maximized(!handle.is_maximized());
        }
    });

    actions.on_close(|| {
        let _ = slint::quit_event_loop();
    });
}
