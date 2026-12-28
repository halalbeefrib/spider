use crate::spider_list::SpiderList;
use anyhow::Result;

pub struct Spider {
    lists: Vec<SpiderList>,
}

impl Spider {
    pub fn init() -> Result<Self> {
        println!("Initialized spider!");
        Ok(Self { lists: Vec::new() })
    }

    pub fn save() -> Result<()> {
        Ok(())
    }
}
