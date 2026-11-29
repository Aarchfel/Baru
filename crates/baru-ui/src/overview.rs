use std::{cell::RefCell, rc::Rc};

use baru_application::Overview;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::{MainWindow, TaskItem};

const VISIBLE_TASKS: usize = 3;

fn render(window: &MainWindow, overview: &Overview) {
    let tasks: Vec<TaskItem> = overview
        .pending(VISIBLE_TASKS)
        .map(|task| TaskItem {
            id: task.id,
            title: task.title.as_str().into(),
        })
        .collect();

    window.set_tasks(ModelRc::new(VecModel::from(tasks)));
    window.set_remaining_label(format!("{:02}", overview.remaining()).into());
    window.set_completed_count(overview.completed() as i32);
    window.set_progress(overview.progress());
}

pub fn bind(window: &MainWindow) {
    let state = Rc::new(RefCell::new(Overview::sample()));
    render(window, &state.borrow());

    let weak = window.as_weak();
    window.on_complete_task(move |id| {
        let Some(window) = weak.upgrade() else { return };
        state.borrow_mut().complete(id);
        render(&window, &state.borrow());
    });
}
