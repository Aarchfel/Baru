use baru_domain::Task;

/// State behind overview page, on memory for now TODO: make it works on sqlite database
#[derive(Debug, Default)]
pub struct Overview {
    tasks: Vec<Task>,
}

impl Overview {
    pub fn new(tasks: Vec<Task>) -> Self {
        Self { tasks }
    }

    /// Placeholder Data for testing, not fully works yet
    pub fn sample() -> Self {
        Self::new(vec![
            Task::new(1, "Set up Cargo workspace", true),
            Task::new(2, "Create base theme", true),
            Task::new(3, "Finish Baru UI prototype", false),
            Task::new(4, "Review programming notes", false),
            Task::new(5, "Practice piano", false),
            Task::new(6, "Write development journal", false),
        ])
    }

    pub fn completed(&self) -> usize {
        self.tasks.iter().filter(|task| task.done).count()
    }

    pub fn remaining(&self) -> usize {
        self.tasks.len() - self.completed()
    }

    pub fn progress(&self) -> f32 {
        if self.tasks.is_empty() {
            return 0.0;
        }
        self.completed() as f32 / self.tasks.len() as f32
    }

    pub fn pending(&self, limit: usize) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter(|task| !task.done).take(limit)
    }

    pub fn complete(&mut self, id: i32) {
        if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
            task.done = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completing_a_task_updates_summary() {
        let mut overview = Overview::sample();
        assert_eq!((overview.remaining(), overview.completed()), (4, 2));

        overview.complete(3);
        overview.complete(3);

        assert_eq!((overview.remaining(), overview.completed()), (3, 3));
        assert_eq!(overview.progress(), 0.5);
        assert_eq!(overview.pending(3).next().map(|t| t.id), Some(4));
    }

    #[test]
    fn empty_overview_has_zero_progress() {
        assert_eq!(Overview::default().progress(), 0.0);
    }
}
