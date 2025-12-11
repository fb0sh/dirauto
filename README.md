# dirauto

*unclutter your shell environment with strategy pattern*

Built with Rust | Strategy Pattern Design | TOML Configuration

`dirauto` is an extension for your shell. It augments existing shells with a new feature that can load and unload environment variables depending on the current directory using a flexible strategy pattern architecture.

## Use cases

- Load 12factor apps environment variables
- Create per-project isolated development environments  
- Load secrets for deployment
- Automate project setup and teardown tasks

## How it works

Before each prompt, dirauto checks for the existence of a `.dirauto.toml` file in the current and parent directories. If the file exists, it is loaded and all exported variables are then made available to the current shell. It also supports custom actions when entering or leaving directories.

It supports hooks for multiple shells through a strategy pattern. This allows project-specific environment variables without cluttering the `~/.profile` file.

Because dirauto is compiled into a single static executable, it is fast enough to be unnoticeable on each prompt. It is also language-agnostic and can be used to build solutions similar to rbenv, pyenv and phpenv.

## Getting Started

### Prerequisites

- Unix-like operating system (macOS, Linux, ...)
- A supported shell (bash, zsh)
- Rust toolchain (for building from source)

### Basic Installation

```bash
# Install from source
cargo install dirauto

# Or build locally
git clone https://github.com/fb0sh/dirauto
cd dirauto
cargo build --release
```

### Hook dirauto into your shell

First, check available shell types:

```bash
dirauto hook
```

Then hook it into your shell configuration:

**For Bash (~/.bashrc):**
```bash
eval "$(dirauto hook --shell bash)"
```

**For Zsh (~/.zshrc):**
```bash
eval "$(dirauto hook --shell zsh)"
```

Now restart your shell.

## Quick demo

To follow along in your shell once dirauto is installed.

```bash
# Create a new folder for demo purposes.
$ mkdir ~/my-project
$ cd ~/my-project

# Show that the FOO environment variable is not loaded.
$ echo ${FOO-nope}
nope

# Create a new .dirauto.toml. This file is TOML configuration that is going to be loaded by dirauto.
$ cat > .dirauto.toml << EOF
[env]
FOO = "foo"

[actions]
on_enter = ["echo 'Entering project'"]
on_leave = ["echo 'Leaving project'"]
EOF

# Register the directory configuration
$ dirauto register
Executing: echo 'Entering project'
echo 'Directory registered: /home/user/my-project'

# Show that the FOO environment variable is loaded.
$ echo ${FOO-nope}
foo

# Exit the project
$ cd ..
$ dirauto unregister
Executing: echo 'Leaving project'
echo 'Directory unregistered: /home/user'

# And now FOO is unset again
$ echo ${FOO-nope}
nope
```

## Configuration

### Environment variables

In the `[env]` section define environment variables to set:

```toml
[env]
DATABASE_URL = "postgresql://localhost/myapp"
API_KEY = "your-api-key"
DEBUG = "true"
NODE_ENV = "development"
```

### Actions

In the `[actions]` section define commands to execute when entering or leaving directories:

```toml
[actions]
on_enter = [
    "echo 'Starting development environment'",
    "docker-compose up -d",
    "npm install",
]

on_leave = [
    "echo 'Cleaning up development environment'",
    "docker-compose down",
]
```

## Command Line Interface

```bash
# Show supported shell types
dirauto hook

# Generate shell-specific hook script
dirauto hook --shell bash
dirauto hook --shell zsh

# Register current directory configuration
dirauto register

# Unregister current directory configuration  
dirauto unregister

# Show current configuration status
dirauto status

# Watch for directory changes
dirauto watch --shell bash

# Use polling mode (for certain filesystems)
dirauto watch --shell bash --polling --interval 1000
```

## Architecture

### Strategy Pattern Design

Dirauto uses a strategy pattern to support multiple shells with clean separation of concerns:

```rust
pub trait ShellStrategy: Send + Sync {
    fn on_enter(&self, config: &Config, env: &mut HashMap<String, String>) -> Result<()>;
    fn on_leave(&self, config: &Config, env: &mut HashMap<String, String>) -> Result<()>;
    fn generate_commands(&self, env: &HashMap<String, String>) -> Result<Vec<String>>;
    fn generate_hook_script(&self) -> Result<String>;
    fn shell_name(&self) -> &'static str;
}
```

### Module Structure

- `shells/`: Shell strategy implementations
  - `mod.rs`: Shell strategy interface definition
  - `bash.rs`: Bash shell strategy
  - `zsh.rs`: Zsh shell strategy
- `hooks.rs`: Configuration structures and strategy factory
- `config.rs`: Configuration file parsing and management
- `watcher.rs`: Directory change monitoring
- `main.rs`: Main program and CLI interface

### Shell Hook Script Generation

Each shell strategy generates its own hook script:
- Bash uses `PROMPT_COMMAND`
- Zsh uses `chpwd` hook

## Comparison with direnv

1. **Strategy Pattern**: Clean architecture supporting multiple shells, easy to extend
2. **TOML Configuration**: More readable and structured than shell scripts
3. **Action System**: Supports custom enter/leave actions beyond environment variables
4. **Rust Implementation**: Memory safe and better performance
5. **Monitoring Options**: Supports both filesystem events and polling

## Development

```bash
# Check code
cargo check

# Run tests
cargo test

# Build release version
cargo build --release

# Install locally
cargo install --path .
```

## Contributing

Bug reports, contributions and forks are welcome. All bugs or other forms of discussion happen on [GitHub Issues](http://github.com/fb0sh/dirauto/issues).

## Testing

To run our tests:

```bash
cargo test
```

## Related Projects

Here is a list of other projects in the same design space:

- [direnv](https://github.com/direnv/direnv) - The original environment switcher
- [autoenv](https://github.com/hyperupcall/autoenv) - Older, popular, and lightweight
- [zsh-autoenv](https://github.com/Tarrasch/zsh-autoenv) - Feature-rich mixture of autoenv and smartcd (Zsh-only)
- [shadowenv](https://github.com/Shopify/shadowenv) - Uses s-expressions to define environment changes
- [mise](https://github.com/jdx/mise) - direnv, make and asdf all in one tool

## License

MIT License - Copyright (C) 2025 @fb0sh and contributors