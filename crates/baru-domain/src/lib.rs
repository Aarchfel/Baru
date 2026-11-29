#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Greeting {
    Morning,
    Afternoon,
    Night,
}

impl Greeting {
    pub fn from_hour(hour: u32) -> Self {
        match hour {
            5..=11 => Self::Morning,
            12..=17 => Self::Afternoon,
            _ => Self::Night,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Morning => "Good morning.",
            Self::Afternoon => "Good afternoon.",
            Self::Night => "Good night.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub done: bool,
}

impl Task {
    pub fn new(id: i32, title: impl Into<String>, done: bool) -> Self {
        Self {
            id,
            title: title.into(),
            done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_boundaries() {
        let cases = [
            (0, Greeting::Night),
            (4, Greeting::Night),
            (5, Greeting::Morning),
            (11, Greeting::Morning),
            (12, Greeting::Afternoon),
            (17, Greeting::Afternoon),
            (18, Greeting::Night),
            (23, Greeting::Night),
        ];
        for (hour, expected) in cases {
            assert_eq!(Greeting::from_hour(hour), expected, "hour {hour}");
        }
    }
}
