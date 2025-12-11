# dirauto

*智能环境管理工具 | Smart Environment Management Tool*

[![Crates.io](https://img.shields.io/crates/v/dirauto.svg)](https://crates.io/crates/dirauto)
[![Rust](https://img.shields.io/badge/rust-1.91+-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

[English](./README.en.md) | [中文](./README.md)


### Overview

`dirauto` is a smart environment management tool that automatically loads and unloads environment variables based on your current directory. Each project can have its own isolated environment configuration without manual setup.

### Features

-  **Auto Switching**: Automatically loads environments when entering directories, cleans when leaving
-  **Project Isolation**: Each project has independent configuration
-  **Fast Performance**: Built with Rust for optimal speed
-  **Simple Config**: Uses TOML format, easy to understand

### Quick Start

#### 1. Install

```bash
# Install from source
cargo install dirauto

# Or build locally
git clone https://github.com/fb0sh/dirauto
cd dirauto
cargo build --release
```

#### 2. Hook Your Shell

```bash
# Bash
eval "$(dirauto hook --shell bash)"

# Zsh
eval "$(dirauto hook --shell zsh)"
```

Add the above command to your `~/.bashrc` or `~/.zshrc` file.

#### 3. Create Configuration

```bash
# Create config file in project directory
dirauto init
```

This creates a `.dirauto.toml` file. Edit it to configure your environment:

```toml
[env]
DATABASE_URL = "postgresql://localhost/myapp"
API_KEY = "your-api-key"

[actions]
on_enter = ["echo 'Entering project directory'"]
on_leave = ["echo 'Leaving project directory'"]
```

#### 4. Done!

Now switch to your project directory and the environment will load automatically. When you leave, it will clean up automatically.

### Commands

- `dirauto init` - Create configuration file
- `dirauto hook --shell <bash|zsh>` - Generate shell hooks
- `dirauto status` - Show current configuration status
