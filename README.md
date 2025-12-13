# DBView 🔍

> Beautiful database schema visualization in your terminal

[![CI](https://github.com/yourusername/dbview/workflows/CI/badge.svg)](https://github.com/yourusername/dbview/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/dbview.svg)](https://crates.io/crates/dbview)

**DBView** is a fast, beautiful TUI (Terminal User Interface) tool for visualizing database schemas. No more heavy GUI tools or complex SQL queries - just point it at your database and explore.

## ✨ Features

- 🚀 **Fast & Lightweight** - Written in Rust for blazing fast performance
- 🎨 **Beautiful TUI** - Modern, intuitive terminal interface with vim-like navigation
- 🔌 **Multi-Database Support** - SQLite, PostgreSQL, MySQL (coming soon)
- 📊 **ER Diagrams** - Visualize table relationships right in your terminal
- 📤 **Export** - Generate Mermaid diagrams, Markdown tables, and more
- 🔍 **Smart Analysis** - Index suggestions, dependency detection, constraint analysis
- 💾 **Zero Configuration** - Works out of the box, no config files needed

## 🚀 Quick Start

### Installation

```bash
# Install via cargo
cargo install dbview

# Or download pre-built binaries from releases
```

### Usage

```bash
# SQLite database
dbview path/to/database.db

# PostgreSQL (coming soon)
dbview postgres://user:pass@localhost/dbname

# MySQL (coming soon)
dbview mysql://user:pass@localhost/dbname
```

## 🎯 Roadmap

- [x] SQLite support
- [ ] PostgreSQL support
- [ ] MySQL support
- [ ] Interactive ER diagram rendering
- [ ] Export to multiple formats
- [ ] Index analysis and suggestions
- [ ] Dependency tree visualization

## 🛠️ Development

Built with:
- [Rust](https://www.rust-lang.org/) - Systems programming language
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [crossterm](https://github.com/crossterm-rs/crossterm) - Cross-platform terminal manipulation

## 📝 License

MIT License - see [LICENSE](LICENSE) for details

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

---

**Status**: 🚧 Under active development - Week 1 of 4

