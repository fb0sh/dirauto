use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::config::ConfigManager;
use crate::hooks::HookStrategyFactory;

const DIRAUTO_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 初始化配置文件
pub fn init_config() -> Result<()> {
    let config_path = PathBuf::from(".dirauto.toml");

    if config_path.exists() {
        println!(
            "Configuration file already exists: {}",
            config_path.display()
        );
        return Ok(());
    }

    let default_config = r#"# Dirauto configuration file
# Environment variables to set when entering this directory
[env]
DIRAUTO_VAR = "dirauto initialized successfully"

# Actions to perform when entering/leaving this directory
[actions]
on_enter = [
    "echo 'Entering project directory'",
#     "source .venv/bin/activate"
]

on_leave = [
    "echo 'Leaving project directory'",
#     "deactivate"
]
"#;

    fs::write(&config_path, default_config)?;
    println!("Created configuration file: {}", config_path.display());
    println!("Edit the file to configure your environment variables and actions.");

    Ok(())
}

/// 生成 shell hook 脚本
pub fn generate_hook_script(shell: Option<String>) -> Result<()> {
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
            let supported_shells = HookStrategyFactory::get_supported_shells();

            println!("Supported shell types:");
            for (name, description) in supported_shells {
                println!("  {:<8} - {}", name, description);
            }
            println!();
            println!("Usage:");
            println!("  dirauto hook --shell <shell_type>");
            println!();
            println!("Examples:");
            for (name, _) in HookStrategyFactory::get_supported_shells() {
                println!("  dirauto hook --shell {}", name);
                break; // 只显示一个示例
            }
        }
    }
    Ok(())
}

/// 加载环境变量（用于 hook）
pub fn load_environment() -> Result<()> {
    // 从环境变量获取 shell 类型，默认为 bash
    let shell_type = std::env::var("DIRAUTO_SHELL_TYPE").unwrap_or_else(|_| "bash".to_string());
    let strategy = HookStrategyFactory::create_strategy(&shell_type);

    let commands = strategy.gen_load_script()?;
    println!("{}", commands);

    Ok(())
}

/// 卸载环境变量（用于 hook）
pub fn unload_environment() -> Result<()> {
    // 从环境变量获取 shell 类型，默认为 bash
    let shell_type = std::env::var("DIRAUTO_SHELL_TYPE").unwrap_or_else(|_| "bash".to_string());
    let strategy = HookStrategyFactory::create_strategy(&shell_type);

    let commands = strategy.gen_unload_script()?;
    println!("{}", commands);

    Ok(())
}

/// 显示当前状态
pub fn show_status() -> Result<()> {
    let config_manager = ConfigManager::new();

    if let Some(config) = config_manager.load_config()? {
        // 获取配置文件路径
        if let Some(config_path) = config_manager.find_config_file()? {
            println!("Active configuration: {}", config_path.display());
        } else {
            println!("Active configuration found (path unavailable)");
        }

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
