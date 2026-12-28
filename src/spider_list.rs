use crate::spider_item::SpiderItem;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct SpiderList {
    items: Vec<SpiderItem>,
}

impl SpiderList {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, item: SpiderItem) {
        self.items.push(item);
    }
}
