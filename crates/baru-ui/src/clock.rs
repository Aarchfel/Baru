use std::time::Duration;

use baru_domain::Greeting;
use chrono::{Local, Timelike};
use slint::{ComponentHandle, Timer, TimerMode};

use crate::MainWindow;

fn refresh(window: &MainWindow) {
    let now = Local::now();

    window.set_greeting(Greeting::from_hour(now.hour()).text().into());
    window.set_date_label(now.format("%A, %B %-d").to_string().to_uppercase().into());
}

pub fn start(window: &MainWindow) -> Timer {
    refresh(window);

    let weak = window.as_weak();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_secs(15), move || {
        if let Some(window) = weak.upgrade() {
            refresh(&window);
        }
    });
    timer
}
