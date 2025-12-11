use crate::hooks::Config;
use anyhow::Result;
use std::collections::HashMap;

pub mod bash;

pub use bash::BashStrategy;

/// Action 类型
#[derive(Debug, Clone)]
pub enum ActionType {
    OnEnter,
    OnLeave,
}

/// Shell 策略接口
pub trait ShellStrategy: Send + Sync {
    /// 生成 shell hook 脚本
    fn gen_hook_script(&self, built_in_env_vars: &HashMap<String, String>) -> Result<String>;

    /// 生成加载环境变量的脚本
    fn gen_load_script(&self) -> Result<String>;

    /// 生成卸载环境变量的脚本
    fn gen_unload_script(&self) -> Result<String>;

    /// 处理 actions（on_enter 或 on_leave）- 默认实现
    fn on_actions(&self, action_type: ActionType) -> Result<Vec<String>> {
        let mut config_manager = crate::config::ConfigManager::new();
        let mut commands = Vec::new();

        if let Some(config) = config_manager.load_config()? {
            if let Some(actions) = &config.actions {
                let action_list = match action_type {
                    ActionType::OnEnter => &actions.on_enter,
                    ActionType::OnLeave => &actions.on_leave,
                };

                if let Some(action_list) = action_list {
                    for cmd in action_list {
                        commands.push(cmd.clone());
                    }
                }
            }
        }

        Ok(commands)
    }

    /// 获取 shell 名称
    fn shell_name(&self) -> &'static str;
}
