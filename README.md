# DBView 🔍

> **Beautiful database schema visualization in your terminal**

[![CI](https://github.com/yourusername/dbview/workflows/CI/badge.svg)](https://github.com/yourusername/dbview/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/dbview.svg)](https://crates.io/crates/dbview)

**DBView** is a blazing-fast TUI (Terminal User Interface) tool for visualizing and analyzing database schemas. No more heavy GUI tools or complex SQL queries - just point it at your database and explore with vim-like keybindings.

```
┌─────────────────────────────────────────────────────────────┐
│ DBView - production_db (47 tables)                          │
├─────────────────────────────────────────────────────────────┤
│ Tables (/: search)                  │ Table: users          │
│                                     │ ├─ Columns: 8         │
│  users (8 columns)        ◄─────────┤ ├─ Primary Key: id    │
│  posts (12 columns)                 │ └─ Foreign Keys: 0    │
│  comments (6 columns)               │                       │
│  ...                                │ ER Diagram:           │
│                                     │   ┌────────────┐      │
└─────────────────────────────────────────────────────────────┘
```

## ✨ Features

- 🚀 **Blazing Fast** - Written in Rust, starts in <100ms
- 🎨 **Beautiful TUI** - Modern terminal UI with vim-like navigation
- 🔌 **Multi-Database** - SQLite, PostgreSQL, MySQL/MariaDB
- 📊 **ER Diagrams** - Visualize relationships in ASCII art
- 🔍 **Smart Search** - Real-time table filtering with `/`
- 📤 **Export** - Mermaid, Markdown, SQL DDL, JSON
- 🔎 **Index Analysis** - Find missing and duplicate indexes
- 🌳 **Dependency Tree** - Safe deletion order, circular dependency detection
- 🔒 **Read-Only** - 100% safe for production databases
- 💾 **Zero Config** - Works out of the box

## 🚀 Quick Start

### Installation

```bash
# From crates.io (coming soon)
cargo install dbview

# From source
git clone https://github.com/yourusername/dbview
cd dbview
cargo install --path .

# Or run directly
cargo build --release
./target/release/dbview
```

### Usage

```bash
# SQLite
dbview ./database.db

# PostgreSQL
dbview postgres://user:password@localhost/dbname

# MySQL
dbview mysql://user:password@localhost/dbname
```

## 📖 Demo

### 1. Browse Tables

Navigate with `j/k`, search with `/`, view details with `Enter`:

```
Tables (5 total, 2 filtered)
  users (5 columns)
  posts (6 columns)      ← selected
  
Press Tab to see details →
```

### 2. View Schema Details

```
Table: posts
├─ Columns:
│  • id - INTEGER NOT NULL [PK]
│  • user_id - INTEGER NOT NULL
│  • title - VARCHAR(200) NOT NULL
│  • content - TEXT
│
└─ Foreign Keys:
   → user_id references users.id
```

### 3. Visualize Relationships

```
┌███████████┐
│   users   │  (focused table)
└─────┬─────┘
      ↓ user_id
┌───────────┐
│   posts   │
└───────────┘
```

### 4. Export Schema

```bash
# In TUI, press 'e' to export
# Or use command line:
dbview demo.db --export mermaid > schema.mermaid.md
```

## 🎯 Key Features

### Multi-Database Support

| Database | Status | Version | Notes |
|----------|--------|---------|-------|
| SQLite | ✅ | 3.x | Full support |
| PostgreSQL | ✅ | 9.0+ | UUID, JSONB, arrays |
| MySQL | ✅ | 5.7+, 8.0+ | InnoDB foreign keys |
| MariaDB | ✅ | 10.x+ | MySQL compatible |

### Smart Analysis

- **Missing Index Detection** - Find foreign keys without indexes
- **Duplicate Index Detection** - Eliminate redundant indexes
- **Dependency Analysis** - Understand table relationships
- **Circular Reference Detection** - Identify problematic cycles

### Export Formats

- **Mermaid** - Embed in GitHub/GitLab README
- **Markdown** - Complete documentation tables
- **SQL DDL** - Recreate schema elsewhere
- **JSON** - Machine-readable schema

## ⌨️ Keyboard Shortcuts

### Navigation
- `j` / `↓` - Move down
- `k` / `↑` - Move up
- `g` - Jump to first table
- `G` - Jump to last table
- `PgUp` / `PgDn` - Page up/down

### Views
- `Tab` / `Space` - Switch view mode
- `Enter` - View table details
- `?` - Show help

### Search
- `/` - Enter search mode
- `ESC` - Exit search / Clear filter

### General
- `q` - Quit
- `Ctrl+C` - Force quit

## 🔒 Safety & Security

**DBView is 100% read-only:**
- ✅ No `INSERT`, `UPDATE`, `DELETE` operations
- ✅ Only queries `information_schema` and system tables
- ✅ Safe to use on production databases
- ✅ Recommends read-only user accounts

```bash
# Create read-only user (PostgreSQL)
CREATE USER dbview_reader WITH PASSWORD 'xxx';
GRANT SELECT ON ALL TABLES IN SCHEMA public TO dbview_reader;

# Connect safely
dbview postgres://dbview_reader:xxx@localhost/production
```

## 📊 Performance

| Metric | Value | Notes |
|--------|-------|-------|
| Binary Size | 2.9 MB | Fully static |
| Startup Time | <100ms | SQLite |
| Memory Usage | ~5-10 MB | Lightweight |
| Database Size | Tested up to 1000+ tables | Lazy loading |

## 🛠️ Development

```bash
# Run tests
cargo test

# Run clippy
cargo clippy

# Format code
cargo fmt

# Run with demo database
cargo run --example create_demo
cargo run demo.db
```

## 🤝 Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## 📝 Documentation

- [Quick Start Guide](docs/QUICKSTART.md)
- [PostgreSQL Setup](docs/POSTGRES_SETUP.md)
- [MySQL Setup](docs/MYSQL_SETUP.md)
- [Contributing Guide](docs/CONTRIBUTING.md)
- [Launch Plan](docs/LAUNCH_PLAN.md)

## 📜 License

MIT License - see [LICENSE](LICENSE) for details

## 🌟 Why DBView?

### vs GUI Tools (DBeaver, pgAdmin)
- ✅ Faster startup (<100ms vs 10s+)
- ✅ Lighter weight (3MB vs 200MB+)
- ✅ Terminal-native (SSH-friendly)
- ✅ Vim keybindings

### vs CLI Tools (psql, mysql)
- ✅ Visual ER diagrams
- ✅ Interactive navigation
- ✅ No SQL knowledge required
- ✅ Cross-database compatible

### vs Schema Export Tools
- ✅ Real-time exploration
- ✅ Multiple export formats
- ✅ Analysis & recommendations
- ✅ Beautiful visualizations

## 🎯 Roadmap

- [x] SQLite support
- [x] PostgreSQL support
- [x] MySQL support
- [x] ER diagram visualization
- [x] Search/filter
- [x] Export (Mermaid, Markdown, SQL)
- [x] Index analysis
- [x] Dependency detection
- [ ] SQL Server support
- [ ] Oracle support
- [ ] Interactive query builder
- [ ] Schema diff tool

## ⭐ Star History

[![Star History Chart](https://api.star-history.com/svg?repos=yourusername/dbview&type=Date)](https://star-history.com/#yourusername/dbview&Date)

## 🙏 Acknowledgments

Built with:
- [Rust](https://www.rust-lang.org/) - Systems programming language
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [tokio](https://tokio.rs/) - Async runtime

---

**Made with ❤️ by the DBView community**

If you find DBView useful, please consider giving it a ⭐ on GitHub!
