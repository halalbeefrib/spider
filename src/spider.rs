use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use std::{fmt, fs, path::PathBuf};

use crate::spider_list::SpiderList;

#[derive(Serialize, Deserialize, Debug)]
pub struct Spider {
    pub lists: Vec<SpiderList>,
}

impl Default for Spider {
    fn default() -> Self {
        Self {
            lists: vec![SpiderList::new(String::from("Default"))],
        }
    }
}

impl Spider {
    pub fn path() -> Result<PathBuf> {
        Ok(home::home_dir()
            .context("Failed to find users home directory!")?
            .join(".config/spider/spider.json"))
    }

    pub fn init() -> Result<Self> {
        let path = Self::path()?;

        if path.try_exists()? {
            let data = fs::read_to_string(&path)?;
            return Ok(serde_json::from_str(&data)?);
        }

        fs::create_dir_all(path.parent().unwrap())?;

        Ok(Self::default())
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path()?;
        let data = serde_json::to_string_pretty(self)?;

        fs::write(&path, data)
            .with_context(|| format!("Could not write data to path {}", path.display()))?;

        Ok(())
    }

    pub fn get_list(&mut self, name: String) -> Result<&mut SpiderList> {
        self.lists
            .iter_mut()
            .find(|list| list.name == name)
            .with_context(|| format!("Couldn't find list {name}"))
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
