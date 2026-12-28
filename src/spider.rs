use crate::spider_item::{Priority, SpiderItem};
use crate::spider_list::SpiderList;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct Spider {
    lists: Vec<SpiderList>,
}

impl Spider {
    pub fn init() -> Result<Self> {
        Ok(Self { lists: Vec::new() })
    }

    pub fn save() -> Result<()> {
        Ok(())
    }
}
