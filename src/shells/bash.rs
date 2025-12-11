use super::{ActionType, ShellStrategy};
use anyhow::Result;
use std::collections::HashMap;

pub struct BashStrategy;

impl ShellStrategy for BashStrategy {
    fn gen_hook_script(&self, built_in_env_vars: &HashMap<String, String>) -> Result<String> {
        let mut env_exports = String::new();

        // 生成环境变量导出语句
        for (key, value) in built_in_env_vars {
            env_exports.push_str(&format!("export {}=\"{}\"\n", key, value));
        }

        Ok(format!(
            r#"
# Dirauto hook for bash
{}

_dirauto_hook() {{
    local new_pwd="$PWD"
    
    # 只在目录变化时触发
    if [[ "$DIRAUTO_OLD_PWD" != "$new_pwd" ]]; then
        # 如果之前有配置，先清理
        if [[ -n "$DIRAUTO_OLD_PWD" ]] && [[ -f "$DIRAUTO_OLD_PWD/.dirauto.toml" ]]; then
            eval "$(dirauto unload)"
        fi
        
        # 如果当前目录有配置，加载
        if [[ -f ".dirauto.toml" ]]; then
            eval "$(dirauto load)"
        fi
    fi
    
    # 更新旧目录路径
    export DIRAUTO_OLD_PWD="$new_pwd"
}}

# 使用 PROMPT_COMMAND 来在每次提示符显示前检查目录变化
if [[ -n "$PROMPT_COMMAND" ]]; then
    PROMPT_COMMAND="_dirauto_hook; $PROMPT_COMMAND"
else
    PROMPT_COMMAND="_dirauto_hook"
fi

# 初始化
_dirauto_hook
"#,
            env_exports.trim()
        ))
    }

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
                all_commands.push(format!("export {}=\"{}\"", key, value));
            }
        }

        Ok(all_commands.join("; "))
    }

    fn gen_unload_script(&self) -> Result<String> {
        let config_manager = crate::config::ConfigManager::new();
        let mut unload_commands = Vec::new();

        if let Some(config) = config_manager.load_config()? {
            // 添加 leave actions
            let action_commands = self.on_actions(ActionType::OnLeave)?;
            unload_commands.extend(action_commands);

            // 添加环境变量清理命令
            if let Some(env_vars) = &config.env {
                for key in env_vars.keys() {
                    unload_commands.push(format!("unset {}", key));
                }
            }
        }

        // 总是清理 DIRAUTO_OLD_PWD
        unload_commands.push("unset DIRAUTO_OLD_PWD".to_string());

        Ok(unload_commands.join("; "))
    }

    fn shell_meta(&self) -> (&'static str, &'static str) {
        ("bash", "Bourne Again Shell")
    }
}
