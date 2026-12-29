use crate::spider_item::Priority;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    Get,
    New {
        content: String,

        #[clap(short, long, default_value_t, value_enum)]
        priority: Priority,
    },
    Done {
        index: usize,
    },
}
