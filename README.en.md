# dirauto

*智能环境管理工具 | Smart Environment Management Tool*

[![Crates.io](https://img.shields.io/crates/v/dirauto.svg)](https://crates.io/crates/dirauto)
[![Rust](https://img.shields.io/badge/rust-1.91+-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

[English](./README.en.md) | [中文](./README.md)


### Overview

`dirauto` — A lightweight, directory-aware environment manager written in Rust.It automatically loads environments when you enter a directory and cleans them up when you leave, giving every project its own isolated ENV and automation hooks.
- It follows a single-responsibility design: a pure “directory enter/leave rule controller.”
No bloated plugins, no trying to do everything — it focuses on one thing: keeping every project clean and isolated.

### Features

-  **Auto Switching**: Automatically loads environments when entering directories, cleans when leaving
-  **Project Isolation**: Each project has independent configuration
-  **Fast Performance**: Built with Rust for optimal speed
-  **Simple Config**: Uses TOML format, easy to understand

-  **Hooks**: Support for on_enter / on_leave scripts for automatic actions.

### Demonstration
[![asciicast](https://asciinema.org/a/TsLKgDzdmI0cGvwYm7dDSEIuf.svg)](https://asciinema.org/a/TsLKgDzdmI0cGvwYm7dDSEIuf)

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
# Dirauto configuration file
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
```

#### 4. Verify Configuration

Reload your shell configuration or restart your terminal, then verify dirauto is working:

```bash
# Check environment variables
env | grep 'DIRAUTO'
```

You should see similar output:
```bash
DIRAUTO_VERSION=1.0.0
DIRAUTO_OLD_PWD=/home/yourusername
DIRAUTO_SHELL_TYPE=bash
```

#### 5. Done!

Now switch to your project directory and the environment will load automatically. When you leave, it will clean up automatically.

### Commands

- `dirauto init` - Create configuration file
- `dirauto hook --shell <bash|zsh>` - Generate shell hooks
- `dirauto status` - Show current configuration status
