#[derive(Debug)]
pub enum Priority {
    High,
    Normal,
    Low,
}

#[derive(Debug)]
pub struct SpiderItem {
    priority: Priority,
    content: String,
}

impl SpiderItem {
    pub fn new(priority: Priority, content: String) -> Self {
        Self { priority, content }
    }
}
