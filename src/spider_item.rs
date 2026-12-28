use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum Priority {
    High,
    Normal,
    Low,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SpiderItem {
    priority: Priority,
    content: String,
}

impl SpiderItem {
    pub fn new(priority: Priority, content: String) -> Self {
        Self { priority, content }
    }
}
