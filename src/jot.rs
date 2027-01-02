use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use std::{env, fmt, fs, io::ErrorKind, path::PathBuf};

use crate::jot_group::JotGroup;

#[derive(Serialize, Deserialize, Debug)]
pub struct Jot {
    // Vec of JotGroup rather than JotEntry to allow future impl of different named lists of todo items
    pub groups: Vec<JotGroup>,
}

impl Default for Jot {
    fn default() -> Self {
        Self {
            groups: vec![JotGroup::new(String::from("Default"))],
        }
    }
}

impl Jot {
    pub fn path() -> PathBuf {
        env::home_dir()
            .expect("Failed to find users home directory!")
            .join(".config/jot/jot.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();

        match fs::read_to_string(&path) {
            Ok(data) => Ok(serde_json::from_str(&data)?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        let data = serde_json::to_string_pretty(self)?;

        fs::create_dir_all(path.parent().unwrap())?;

        fs::write(&path, data)
            .with_context(|| format!("Could not write data to path {}", path.display()))
    }

    pub fn get_group(&mut self, name: String) -> Result<&mut JotGroup> {
        self.groups
            .iter_mut()
            .find(|list| list.name == name)
            .with_context(|| format!("Couldn't find list {name}"))
    }
}

impl fmt::Display for Jot {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for list in &self.lists {
            write!(f, "{}", list)?;
        }

        Ok(())
    }
}
