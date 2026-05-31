mod cli;
mod commands;
mod config;
mod error;

use clap::Parser;
use cli::{AuthTarget, Cli, Command, ConfigTarget, ListTarget};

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
        Command::Add { name, version, loader, loader_build, memory_min, memory_max } => {
            commands::add::add(name, version, loader, loader_build, memory_min, memory_max).await
        }
        Command::Remove { name, force } => commands::remove::remove(name, force).await,
        Command::Play { name, username } => commands::play::play(name, username).await,
        Command::Config { target } => match target {
            ConfigTarget::Show => commands::config::show().await,
            ConfigTarget::Set { key, value } => commands::config::set(key, value).await,
        },
        Command::Auth { target } => match target {
            AuthTarget::Login => commands::auth::login().await,
            AuthTarget::Logout => commands::auth::logout().await,
            AuthTarget::Status => commands::auth::status().await,
        },
    }
}
