use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "xlauncher",
    about = "A CLI Minecraft launcher",
    version
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// List versions or instances
    List {
        #[command(subcommand)]
        target: ListTarget,
    },
    /// Create a new instance
    Add {
        /// Minecraft version (e.g. 1.20.1, latest_release, latest_snapshot)
        version: String,
        /// Instance name (defaults to "<loader>-<version>" or "<version>")
        #[arg(short, long)]
        name: Option<String>,
        /// Mod loader: fabric, forge, neoforge, quilt, legacyfabric
        #[arg(short, long)]
        loader: Option<String>,
        /// Loader build (default: latest)
        #[arg(long, default_value = "latest")]
        loader_build: String,
        /// Minimum JVM memory (default: 1G)
        #[arg(long, alias = "min-mem", default_value = "1G")]
        memory_min: String,
        /// Maximum JVM memory (default: 2G)
        #[arg(long, alias = "max-mem", default_value = "2G")]
        memory_max: String,
    },
    /// Remove an instance
    Remove {
        /// Instance name
        name: String,
        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },
    /// Download and launch an instance
    Play {
        /// Instance name
        name: String,
        /// Override player username
        #[arg(long)]
        username: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ListTarget {
    /// List installed versions; use --remote for Mojang catalog
    Versions {
        /// Version range filter (e.g. "1.20" shows 1.20, 1.20.1, 1.20.2 …)
        filter: Option<String>,
        /// List from Mojang instead of local installs
        #[arg(long)]
        remote: bool,
        /// Include snapshots (only with --remote)
        #[arg(short, long)]
        snapshots: bool,
        /// Max results (only with --remote, default: 20)
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },
    /// List configured instances
    Instances,
}
