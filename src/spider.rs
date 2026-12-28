use crate::spider_item::{Priority, SpiderItem};
use crate::spider_list::SpiderList;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;

#[derive(Serialize, Deserialize, Debug)]
pub struct Spider {
    lists: Vec<SpiderList>,
}

impl Spider {
    pub fn init() -> Result<Self> {
        let home = home::home_dir()
            .ok_or_else(|| anyhow!("Failed to find the users home directory! See spider --help"))?;
        let path = home.join(".config").join("spider").join("spider.json");

        if path.exists() {
            let data = fs::read_to_string(&path)?;
            let instance: Spider = serde_json::from_str(&data)?;

            return Ok(instance);
        }

        fs::create_dir_all(path.parent().unwrap())?;

        Ok(Self { lists: Vec::new() })
    }

    pub fn save(&self) -> Result<()> {
        let home = home::home_dir()
            .ok_or_else(|| anyhow!("Failed to find the users home directory! See spider --help"))?;
        let path = home.join(".config").join("spider").join("spider.json");

        let data = serde_json::to_string_pretty(self)?;
        fs::write(path, serde_json::to_string_pretty(self).unwrap())?;

        Ok(())
    }
}

impl fmt::Display for Spider {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for list in &self.lists {
            write!(f, "{}", list)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t() {
        let mut instance = Spider::init().unwrap();

        let mut list = SpiderList::new();
        let item = SpiderItem::new(Priority::High, String::from("hi"));

        list.add(item);

        instance.lists.push(list);

        let output = instance.to_string();
        assert_eq!(output, "[0] hi");
    }
}
