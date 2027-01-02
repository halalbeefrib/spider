use serde::{Deserialize, Serialize};

use std::fmt;

#[derive(clap::ValueEnum, Clone, Default, Serialize, Deserialize, Debug)]
pub enum Priority {
    #[default]
    Normal,
    High,
    Low,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct JotEntry {
    priority: Priority,
    content: String,
    pub done: bool,
}

impl JotEntry {
    pub fn new(priority: Priority, content: String) -> Self {
        Self {
            priority,
            content,
            done: false,
        }
    }

    pub fn done(&mut self) {
        self.done = true;
    }
}

impl fmt::Display for JotEntry {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.done {
            write!(f, "\x1b[9m{}\x1b[0m", self.content)
        } else {
            write!(f, "{}", self.content)
        }
    }
}
