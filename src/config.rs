use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Action 类型
#[derive(Debug, Clone)]
pub enum ActionType {
    OnEnter,
    OnLeave,
}

#[derive(Debug, serde::Deserialize, Clone)]
pub struct Actions {
    pub on_enter: Option<Vec<String>>,
    pub on_leave: Option<Vec<String>>,
}

/// 配置结构
#[derive(Debug, serde::Deserialize, Clone)]
pub struct Config {
    pub env: Option<HashMap<String, String>>,
    pub actions: Option<Actions>,
}

/// 配置管理器
pub struct ConfigManager;

impl ConfigManager {
    /// 创建新的配置管理器
    pub fn new() -> Self {
        Self
    }

    /// 查找并加载配置文件
    pub fn load_config(&self) -> Result<Option<Config>> {
        let config_path = self.find_config_file()?;

        if let Some(path) = config_path {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config file: {:?}", path))?;

            let config: Config = toml::from_str(&content)
                .with_context(|| format!("Failed to parse config file: {:?}", path))?;

            Ok(Some(config))
        } else {
            Ok(None)
        }
    }

    /// 查找配置文件（从当前目录向上递归）
    pub fn find_config_file(&self) -> Result<Option<PathBuf>> {
        let current_dir = std::env::current_dir()?;
        let mut dir = current_dir.as_path();

        loop {
            let config_path = dir.join(".dirauto.toml");

            if config_path.exists() {
                return Ok(Some(config_path));
            }

            // 移动到父目录
            match dir.parent() {
                Some(parent) => dir = parent,
                None => break, // 已经到达根目录
            }
        }

        Ok(None)
    }
}
