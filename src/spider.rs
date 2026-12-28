use std::fmt;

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
