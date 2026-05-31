mod cli;
mod commands;
mod config;
mod error;

use clap::Parser;
use cli::{Cli, Command, ListTarget};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> error::Result<()> {
    match cli.command {
        Command::List { target } => match target {
            ListTarget::Versions { filter, remote, snapshots, limit } => {
                commands::list::versions(filter, remote, snapshots, limit).await
            }
            ListTarget::Instances => commands::list::instances().await,
        },
        Command::Add { version, name, loader, loader_build, memory_min, memory_max } => {
            commands::add::add(version, name, loader, loader_build, memory_min, memory_max).await
        }
        Command::Remove { name, force } => commands::remove::remove(name, force).await,
        Command::Play { name, username } => commands::play::play(name, username).await,
    }
}
