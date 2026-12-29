mod args;
mod spider;
mod spider_item;
mod spider_list;

use anyhow::{Context, Result};
use args::{Args, Commands};

use clap::Parser;
use spider::Spider;
use spider_item::SpiderItem;

fn main() -> Result<()> {
    let args = Args::parse();
    let mut spider = Spider::init().context("Failed to initialize Spider!")?;

    run(&mut spider, args.list, args.command)
}

fn run(spider: &mut Spider, list: String, command: Commands) -> Result<()> {
    match command {
        Commands::Get => {
            println!("{spider}");
            return Ok(());
        }
        Commands::New { content, priority } => {
            spider
                .get_list(list)?
                .add(SpiderItem::new(priority, content));
        }
        Commands::Done { index } => {
            spider.get_list(list)?.get_mut(index - 1)?.done();
        }
    }

    spider.save()
}
