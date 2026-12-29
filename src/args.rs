use crate::spider_item::Priority;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(short, long, global = true, default_value = "Default")]
    pub list: String,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    Get,
    New {
        #[clap(short, long, default_value_t, value_enum)]
        priority: Priority,
        content: String,
    },
    Done {
        index: usize,
    },
}
