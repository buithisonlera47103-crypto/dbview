# Changelog

All notable changes to DBView will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial release preparation
- Comprehensive documentation
- Multi-platform CI/CD

## [0.1.0] - 2025-12-13 (planned)

### Added
- **Multi-Database Support**
  - SQLite 3.x full support
  - PostgreSQL 9.0+ support with advanced types (UUID, JSONB)
  - MySQL 5.7+/8.0+ and MariaDB 10.x+ support

- **Terminal UI**
  - Beautiful TUI with ratatui
  - 4 view modes: Table List, Details, ER Diagram, Help
  - Vim-like navigation (j/k/g/G)
  - Split-screen layout (30%/70%)
  
- **Search & Filter**
  - Real-time table filtering with `/`
  - Highlight matching text
  - ESC to clear filter
  
- **ER Diagram Visualization**
  - ASCII art table boxes
  - Foreign key relationship arrows
  - Focused table mode
  - Schema overview mode

- **Export Functionality**
  - Mermaid ER diagrams (GitHub/GitLab README ready)
  - Markdown documentation tables
  - SQL DDL (recreate schema)
  - JSON schema export

- **Smart Analysis**
  - Missing index detection on foreign keys
  - Duplicate index detection
  - Dependency tree calculation
  - Circular dependency detection

- **Read-Only Safety**
  - 100% read-only operations
  - Safe for production databases
  - Only queries system tables

### Technical
- Written in Rust for performance and safety
- Async/await with tokio
- Cross-platform: Linux, macOS, Windows
- Static binaries (no runtime dependencies)
- Comprehensive error handling

### Documentation
- Quick start guide
- Database-specific setup guides (PostgreSQL, MySQL)
- Testing documentation
- Contributing guidelines
- Example code and demos

### Development Tools
- Multi-database Docker test suite
- Schema export examples
- Analysis demo tools
- Automated verification scripts

## Development Timeline

- **Week 1** (Dec 13): SQLite support + Basic TUI + ER diagrams
- **Week 2** (Dec 13): PostgreSQL + MySQL + Search + Multi-panel
- **Week 3** (Dec 13): Export + Analysis + Advanced features
- **Week 4** (planned): Documentation + Packaging + Launch

---

[Unreleased]: https://github.com/yourusername/dbview/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yourusername/dbview/releases/tag/v0.1.0

