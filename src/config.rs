use crate::hooks::Config;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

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

            self.config = Some(config.clone());
            self.current_dir = path.parent().unwrap_or(&Path::new("/")).to_path_buf();

            Ok(Some(config))
        } else {
            self.config = None;
            Ok(None)
        }
    }

    /// 查找配置文件（从当前目录向上递归）
    fn find_config_file(&self) -> Result<Option<PathBuf>> {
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

    /// 获取配置文件所在目录
    pub fn get_config_dir(&self) -> &Path {
        &self.current_dir
    }
}
