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
        let home = home::home_dir().context("Couldn't access home dir!")?;

        let path = home
            .join(".config")
            .join("spider")
            .join("spider.json")
            .join("ljffffffffffwelkfjweflkjwflkwjf");

        if path.exists() {
            let data = fs::read_to_string(&path).context("Couldn't read spider.json!")?;

            let instance: Spider =
                serde_json::from_str(&data).context("Failed to serialize spider.json!")?;

            return Ok(instance);
        }

        let parent = path.parent().context("Invalid parent path!")?;

        fs::create_dir_all(parent).context("Failed to create directory")?;

        Ok(Self { lists: Vec::new() })
    }

    pub fn save(&mut self) -> Result<()> {
        let home = home::home_dir().context("Couldn't access home dir!")?;

        let path = home.join(".config").join("spider").join("spider.json");

        let data =
            serde_json::to_string_pretty(self).context("Failed to serialize spider instance!")?;

        fs::write(path, data).context("Failed to write spider.json")?;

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
