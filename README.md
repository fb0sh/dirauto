# dirauto

*智能环境管理工具 | Smart Environment Management Tool*

[![Crates.io](https://img.shields.io/crates/v/dirauto.svg)](https://crates.io/crates/dirauto)
[![Rust](https://img.shields.io/badge/rust-1.91+-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

[English](./README.en.md) | [中文](./README.md)

---

### 简介

`dirauto` 是一个智能的环境管理工具，可以根据你所在的目录自动加载和卸载环境变量。每个项目可以有自己独立的环境配置，无需手动设置。

### 特性

-  **自动切换**：进入目录时自动加载环境，离开时自动清理
-  **项目隔离**：每个项目独立配置，互不干扰  
-  **快速响应**：Rust 编写，性能卓越
-  **简单配置**：使用 TOML 格式，通俗易懂

### 快速开始

#### 1. 安装

```bash
# 从源码安装
cargo install dirauto

# 或本地构建
git clone https://github.com/fb0sh/dirauto
cd dirauto
cargo build --release
```

#### 2. 配置 Shell

```bash
# Bash
eval "$(dirauto hook --shell bash)"

# Zsh  
eval "$(dirauto hook --shell zsh)"
```

把上述命令添加到你的 `~/.bashrc` 或 `~/.zshrc` 文件中。

#### 3. 创建配置

```bash
# 在项目目录创建配置文件
dirauto init
```

这会创建一个 `.dirauto.toml` 文件，编辑它来配置你的环境：

```toml
[env]
DATABASE_URL = "postgresql://localhost/myapp"
API_KEY = "your-api-key"

[actions]
on_enter = ["echo '进入项目目录'"]
on_leave = ["echo '离开项目目录'"]
```

#### 4. 完成！

现在切换到项目目录，环境会自动加载。离开目录时，环境会自动清理。

### 命令说明

- `dirauto init` - 创建配置文件
- `dirauto hook --shell <bash|zsh>` - 生成 Shell 钩子
- `dirauto status` - 查看当前配置状态

---



## License

MIT