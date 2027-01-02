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

    run(&mut jot, args.group, args.command)
}

fn run(jot: &mut Jot, name: String, command: Commands) -> Result<()> {
    let group = jot.get_group(name)?;

    match command {
        Commands::Get => {
            println!("{jot}");
            return Ok(());
        }
        Commands::New { content, priority } => group.add(JotEntry::new(priority, content)),
        Commands::Done { index } => group.get_mut(index - 1)?.done(),
        Commands::Clear { all } => group.clear(all),
    }

    jot.save()
}
