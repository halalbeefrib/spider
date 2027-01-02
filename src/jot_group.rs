use crate::jot_entry::JotEntry;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use std::fmt;

#[derive(Serialize, Deserialize, Debug)]
pub struct JotGroup {
    pub name: String,
    entries: Vec<JotEntry>,
}

impl JotGroup {
    pub fn new(name: String) -> Self {
        Self {
            name,
            entries: Vec::new(),
        }
    }

    pub fn add(&mut self, item: JotEntry) {
        self.entries.push(item);
    }

    pub fn clear(&mut self, all: bool) {
        self.entries.retain(|item| !all && !item.done);
    }

    pub fn get_mut(&mut self, index: usize) -> Result<&mut JotEntry> {
        self.entries
            .get_mut(index)
            .with_context(|| format!("Item not found at index {index}"))
    }
}

impl fmt::Display for JotGroup {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (index, item) in self.entries.iter().enumerate() {
            writeln!(f, "[{}] {}", index + 1, item)?;
        }

        Ok(())
    }
}
