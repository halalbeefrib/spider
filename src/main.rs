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

fn main() -> anyhow::Result<()> {
    let mut instance = Spider::init().expect("Failed to initialize Spider!");

    let args = Args::parse();

    match args.command {
        Commands::Get => println!("{instance}"),
        Commands::New { content, priority } => {
            instance
                .get_default_list()?
                .add(SpiderItem::new(priority, content));
            instance.save()?;
        }
        Commands::Done { index } => {
            instance.get_default_list()?.get_mut(index - 1)?.done();
            instance.save()?;
        }
    }

    Ok(())
}
