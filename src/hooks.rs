use std::collections::HashMap;

/// 配置结构
#[derive(Debug, serde::Deserialize, Clone)]
pub struct Config {
    pub env: Option<HashMap<String, String>>,
    pub actions: Option<Actions>,
}

#[derive(Debug, serde::Deserialize, Clone)]
pub struct Actions {
    pub on_enter: Option<Vec<String>>,
    pub on_leave: Option<Vec<String>>,
}

// 重新导出 shell 策略
pub use crate::shells::{BashStrategy, ShellStrategy};

/// Hook 策略工厂
pub struct HookStrategyFactory;

impl HookStrategyFactory {
    pub fn create_strategy(shell_type: &str) -> Box<dyn ShellStrategy> {
        match shell_type {
            "bash" => Box::new(BashStrategy),
            _ => panic!("Unsupported shell type: {}", shell_type),
        }
    }

    /// 获取所有支持的 shell 类型
    pub fn get_supported_shells() -> Vec<(&'static str, &'static str)> {
        vec![BashStrategy.shell_meta()]
    }
}
