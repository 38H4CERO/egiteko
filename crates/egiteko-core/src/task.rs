
#[derive(Debug)]
pub struct Task {
    pub title: String,
    pub id: Option<String>,
    pub completed: bool,
    pub estimate: Option<u32>,
    pub priority: Option<Priority>,
    pub requires: Vec<String>,
    pub after: Vec<String>,
    pub children: Vec<Task>,
}

#[derive(Debug, Default)]
pub enum Priority{
    Backlog,
    Low,
    #[default]
    Normal,
    High,
    Critical,
}

impl Task {
    pub fn new(title: String, completed: bool) -> Self {
        Task {
            title,
            id: None,
            completed,
            estimate: None,
            priority: None,
            requires: vec![],
            after: vec![],
            children: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(4, 4);
    }
}
