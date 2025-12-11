use anyhow::Result;
use clap::{Parser, Subcommand};
use std::collections::HashMap;

mod config;
mod hooks;
mod shells;

const DIRAUTO_VERSION: &str = env!("CARGO_PKG_VERSION");

use config::ConfigManager;
use hooks::HookStrategyFactory;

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

/// 生成 shell hook 脚本
fn generate_hook_script(shell: Option<String>) -> Result<()> {
    match shell {
        Some(shell_type) => {
            let strategy = HookStrategyFactory::create_strategy(&shell_type);

            // 创建包含内置环境变量的映射
            let mut env_vars = HashMap::new();
            env_vars.insert("DIRAUTO_VERSION".to_string(), DIRAUTO_VERSION.to_string());
            env_vars.insert("DIRAUTO_SHELL_TYPE".to_string(), shell_type.clone());

            let script = strategy.gen_hook_script(&env_vars)?;
            println!("{}", script);
        }
        None => {
            // 列出支持的 shell 类型
            println!("Supported shell types:");
            println!("  bash    - Bourne Again Shell");
            println!("  zsh     - Z Shell");
            println!();
            println!("Usage:");
            println!("  dirauto hook --shell <shell_type>");
            println!();
            println!("Examples:");
            println!("  dirauto hook --shell bash");
            println!("  dirauto hook --shell zsh");
        }
    }
    Ok(())
}

/// 加载环境变量（用于 hook）
fn load_environment() -> Result<()> {
    // 从环境变量获取 shell 类型，默认为 bash
    let shell_type = std::env::var("DIRAUTO_SHELL_TYPE").unwrap_or_else(|_| "bash".to_string());
    let strategy = HookStrategyFactory::create_strategy(&shell_type);

    let commands = strategy.gen_load_script()?;
    println!("{}", commands);

    Ok(())
}

/// 卸载环境变量（用于 hook）
fn unload_environment() -> Result<()> {
    // 从环境变量获取 shell 类型，默认为 bash
    let shell_type = std::env::var("DIRAUTO_SHELL_TYPE").unwrap_or_else(|_| "bash".to_string());
    let strategy = HookStrategyFactory::create_strategy(&shell_type);

    let commands = strategy.gen_unload_script()?;
    println!("{}", commands);

    Ok(())
}

/// 显示当前状态
fn show_status() -> Result<()> {
    let mut config_manager = ConfigManager::new();

    if let Some(config) = config_manager.load_config()? {
        println!(
            "Active configuration: {}",
            config_manager.get_config_dir().display()
        );

        if let Some(env_vars) = &config.env {
            println!("\nEnvironment variables:");
            for (key, value) in env_vars {
                println!("  {}={}", key, value);
            }
        }

        if let Some(actions) = &config.actions {
            if let Some(on_enter) = &actions.on_enter {
                println!("\nOn enter actions:");
                for action in on_enter {
                    println!("  {}", action);
                }
            }

            if let Some(on_leave) = &actions.on_leave {
                println!("\nOn leave actions:");
                for action in on_leave {
                    println!("  {}", action);
                }
            }
        }
    } else {
        println!("No active configuration found");
    }

    Ok(())
}
