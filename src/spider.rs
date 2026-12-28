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
        let item = SpiderItem::new(Priority::Normal, String::from("Eat shit"));

        let item2 = SpiderItem::new(Priority::Normal, String::from("Suck cock"));

        let mut list = SpiderList::new();

        list.add(item);
        list.add(item2);

        let serialized = serde_json::to_string_pretty(&list)?;
        println!("{serialized}");

        println!("Initialized spider!");
        Ok(Self { lists: vec![list] })
    }

    pub fn save() -> Result<()> {
        Ok(())
    }
}
