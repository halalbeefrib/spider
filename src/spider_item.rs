use serde::{Deserialize, Serialize};
use std::fmt;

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

impl fmt::Display for SpiderItem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.content)
    }
}
