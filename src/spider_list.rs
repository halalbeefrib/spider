use crate::spider_item::SpiderItem;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use std::fmt;

#[derive(Serialize, Deserialize, Debug)]
pub struct SpiderList {
    pub name: String,
    items: Vec<SpiderItem>,
}

impl SpiderList {
    pub fn new(name: String) -> Self {
        Self {
            name,
            items: Vec::new(),
        }
    }

    pub fn add(&mut self, item: SpiderItem) {
        self.items.push(item);
    }

    pub fn get_mut(&mut self, index: usize) -> Result<&mut SpiderItem> {
        self.items
            .get_mut(index)
            .with_context(|| format!("Item not found at index {index}"))
    }
}

impl fmt::Display for SpiderList {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (index, item) in self.items.iter().enumerate() {
            writeln!(f, "[{}] {}", index + 1, item)?;
        }

        Ok(())
    }
}
