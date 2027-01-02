mod args;
mod jot;
mod jot_entry;
mod jot_group;

use anyhow::{Context, Result};
use args::{Args, Commands};

use clap::Parser;
use jot::Jot;
use jot_entry::JotEntry;

fn main() -> Result<()> {
    let args = Args::parse();
    let mut jot = Jot::load().context("Failed to initialize Spider!")?;

    run(&mut jot, args.list, args.command)
}

fn run(jot: &mut Jot, name: String, command: Commands) -> Result<()> {
    let list = jot.get_list(name)?;

    match command {
        Commands::Get => {
            println!("{jot}");
            return Ok(());
        }
        Commands::New { content, priority } => list.add(JotEntry::new(priority, content)),
        Commands::Done { index } => list.get_mut(index - 1)?.done(),
        Commands::Clear { all } => list.clear(all),
    }

    jot.save()
}
