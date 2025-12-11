use crate::config::ActionType;
use anyhow::Result;
use std::collections::HashMap;
pub mod bash;

pub use bash::BashStrategy;

/// Shell 策略接口
pub trait ShellStrategy: Send + Sync {
    /// 获取 shell 元信息 (名称, 描述)
    fn shell_meta(&self) -> (&'static str, &'static str);

    /// command joiner for generate load/unload script
    fn command_joiner(&self) -> &'static str {
        "\n"
    }

    /// how to generate environment variables
    /// ("export KEY=VALUE", "unset KEY")
    fn shell_env_template(&self, key: &str, value: &str) -> (String, String);

    /// shell hook 模板 for generate shell hook script
    fn shell_hook_template(&self) -> &'static str;

    /// generate environment variables
    fn gen_shell_env_vars(&self, env_vars: &HashMap<String, String>) -> String {
        env_vars
            .iter()
            .map(|(key, value)| self.shell_env_template(key, value).0)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// 生成 shell hook 脚本
    fn gen_shell_hook_script(&self, built_in_env_vars: &HashMap<String, String>) -> Result<String> {
        Ok(format!(
            "{}\n{}",
            self.gen_shell_env_vars(built_in_env_vars),
            self.shell_hook_template()
        ))
    }

    /// 生成加载环境变量的脚本
    fn gen_load_script(&self) -> Result<String> {
        let config_manager = crate::config::ConfigManager::new();
        let mut all_commands = Vec::new();

        if let Some(config) = config_manager.load_config()? {
            // 添加 enter actions
            let mut env = HashMap::new();

            // 设置环境变量
            if let Some(env_vars) = &config.env {
                for (key, value) in env_vars {
                    env.insert(key.clone(), value.clone());
                }
            }

            // 添加 actions 命令
            let action_commands = self.on_actions(ActionType::OnEnter)?;
            all_commands.extend(action_commands);

            // 添加环境变量命令
            for (key, value) in &env {
                all_commands.push(self.shell_env_template(key, value).0);
            }
        }

        Ok(all_commands.join(self.command_joiner()))
    }

    /// 生成卸载环境变量的脚本
    fn gen_unload_script(&self) -> Result<String> {
        let mut unload_commands = Vec::new();

        // 如果设置了 DIRAUTO_OLD_DIR，从旧目录加载配置
        let old_dir = std::env::var("DIRAUTO_OLD_DIR").ok();
        if let Some(ref old_dir_path) = old_dir {
            let config_path = std::path::Path::new(old_dir_path).join(".dirauto.toml");
            if config_path.exists() {
                // 临时切换到旧目录来加载配置
                let current_dir = std::env::current_dir()?;
                std::env::set_current_dir(old_dir_path)?;

                let config_manager = crate::config::ConfigManager::new();
                if let Some(config) = config_manager.load_config()? {
                    // 添加 leave actions
                    let action_commands = self.on_actions(ActionType::OnLeave)?;
                    unload_commands.extend(action_commands);

                    // 添加环境变量清理命令
                    if let Some(env_vars) = &config.env {
                        for key in env_vars.keys() {
                            unload_commands.push(self.shell_env_template(key, "").1);
                        }
                    }
                }

                // 切换回当前目录
                std::env::set_current_dir(current_dir)?;
            }
        }

        // 总是清理 DIRAUTO_OLD_PWD
        unload_commands.push(self.shell_env_template("DIRAUTO_OLD_PWD", "").1);

        Ok(unload_commands.join(self.command_joiner()))
    }

    /// 处理 actions（on_enter 或 on_leave）- 默认实现
    fn on_actions(&self, action_type: ActionType) -> Result<Vec<String>> {
        let config_manager = crate::config::ConfigManager::new();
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
}
