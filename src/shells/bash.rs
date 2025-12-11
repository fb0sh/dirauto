use super::ShellStrategy;

pub struct BashStrategy;

impl ShellStrategy for BashStrategy {
    fn shell_meta(&self) -> (&'static str, &'static str) {
        ("bash", "Bourne Again Shell")
    }

    /// for bash scripts
    /// export key="value"
    fn shell_env_template(&self, key: &str, value: &str) -> (String, String) {
        (
            format!("export {}=\"{}\"", key, value),
            format!("unset {}", key),
        )
    }

    /// in different shell, the hook is different
    /// for bash, we use PROMPT_COMMAND
    fn shell_hook_template(&self) -> &'static str {
        r#"_dirauto_hook() {
    
    local new_pwd="$PWD"    

    # 只在目录变化时触发
    if [[ "$DIRAUTO_OLD_PWD" != "$new_pwd" ]]; then
        # 如果之前有配置，总是先清理（触发 on_leave）
        if [[ -n "$DIRAUTO_OLD_PWD" ]]; then
            export DIRAUTO_OLD_DIR="$DIRAUTO_OLD_PWD"
            eval "$(dirauto unload)"
            unset DIRAUTO_OLD_DIR
        fi
        
        # 如果当前目录有配置，加载（触发 on_enter）
        if [[ -f ".dirauto.toml" ]]; then
            eval "$(dirauto load)"
        fi
    fi

    # 更新旧目录路径
    export DIRAUTO_OLD_PWD="$new_pwd"
}

# 使用 PROMPT_COMMAND 来在每次提示符显示前检查目录变化
if [[ -n "$PROMPT_COMMAND" ]]; then
    PROMPT_COMMAND="_dirauto_hook; $PROMPT_COMMAND"
else
    PROMPT_COMMAND="_dirauto_hook"
fi

# 初始化
_dirauto_hook
"#
    }
}
