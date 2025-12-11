use anyhow::Result;
use clap::{Parser, Subcommand};

mod command;
mod config;
mod hooks;
mod shells;

use command::{generate_hook_script, load_environment, show_status, unload_environment};

#[derive(Parser)]
#[command(name = "dirauto")]
#[command(about = "A direnv-like tool with strategy pattern for shell hooks")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Hook into the current shell
    Hook {
        /// Shell type (bash, zsh, etc.)
        #[arg(short, long)]
        shell: Option<String>,
    },
    /// Load environment for current directory (used by hooks)
    Load,
    /// Unload environment for current directory (used by hooks)
    Unload,
    /// Show current configuration
    Status,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Hook { shell } => {
            generate_hook_script(shell)?;
        }
        Commands::Load => {
            load_environment()?;
        }
        Commands::Unload => {
            unload_environment()?;
        }
        Commands::Status => {
            show_status()?;
        }
    }

    Ok(())
}
