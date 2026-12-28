mod args;
mod spider;
mod spider_item;
mod spider_list;

use args::{Args, Commands};
use clap::Parser;
use spider::Spider;
use spider_item::Priority;
use spider_item::SpiderItem;
use spider_list::SpiderList;

fn main() {
    println!("TODO List:");

    let instance = Spider::init();
    let args = Args::parse();

    match args.command {
        Commands::Get => {
            println!("hi");
        }
    }
}
