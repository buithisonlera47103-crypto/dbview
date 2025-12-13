# Contributing to DBView

Thank you for your interest in contributing to DBView! 🎉

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/dbview`
3. Create a branch: `git checkout -b feature/amazing-feature`
4. Make your changes
5. Test: `cargo test && cargo clippy`
6. Commit: `git commit -m 'Add amazing feature'`
7. Push: `git push origin feature/amazing-feature`
8. Open a Pull Request

## Development Setup

### Prerequisites

- Rust 1.70+ (`rustup update`)
- Docker (for database testing)

### Build and Run

```bash
# Debug build
cargo build
cargo run demo.db

# Release build
cargo build --release

# Run tests
cargo test

# Run examples
cargo run --example create_demo
cargo run --example export_demo
```

### Testing with Docker

```bash
# Test all databases
./test_all_databases.sh  # Linux/Mac
.\test_all_databases.ps1  # Windows
```

## Code Style

- Follow Rust standard style (`cargo fmt`)
- No compiler warnings (`cargo clippy`)
- Add tests for new features
- Document public APIs

## Areas for Contribution

### High Priority

- [ ] Oracle database support
- [ ] SQL Server support
- [ ] Schema diff tool
- [ ] Custom color themes
- [ ] Config file support

### Medium Priority

- [ ] Export to PlantUML
- [ ] Export to DOT/Graphviz
- [ ] Query builder
- [ ] Table data preview
- [ ] Performance benchmarks

### Good First Issues

- [ ] Add more keyboard shortcuts
- [ ] Improve error messages
- [ ] Add unit tests
- [ ] Fix typos in documentation
- [ ] Add examples for other databases

## Pull Request Guidelines

### Before Submitting

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Added tests for new features
- [ ] Updated documentation
- [ ] Followed code style guidelines

### PR Title Format

```
feat: Add Oracle database support
fix: Correct PostgreSQL type mapping
docs: Update installation guide
test: Add MySQL integration tests
```

### PR Description Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation update

## Testing
How did you test this?

## Screenshots (if applicable)
```

## Architecture Overview

```
dbview/
├── src/
│   ├── db/          # Database connectors
│   ├── models/      # Data structures
│   ├── tui/         # Terminal UI
│   ├── export/      # Export formats
│   └── analyzer/    # Schema analysis
├── examples/        # Usage examples
└── tests/           # Integration tests
```

### Adding a New Database

1. Create `src/db/yourdb.rs`
2. Implement `DatabaseConnector` trait
3. Add to `src/db/mod.rs`
4. Update `src/main.rs` match statement
5. Add setup guide (`YOURDB_SETUP.md`)
6. Add tests

### Adding an Export Format

1. Create `src/export/format.rs`
2. Implement export function
3. Add to `src/export/mod.rs`
4. Add example usage
5. Update documentation

## Testing

### Unit Tests

```bash
cargo test
```

### Integration Tests

```bash
# Create test database
cargo run --example create_demo

# Test connection
cargo run demo.db
```

### Manual Testing Checklist

- [ ] SQLite connection works
- [ ] PostgreSQL connection works
- [ ] MySQL connection works
- [ ] Navigation works (j/k/g/G)
- [ ] Search works (/)
- [ ] View switching works (Tab)
- [ ] Export works (all formats)

## Documentation

### Code Documentation

```rust
/// Brief description
///
/// # Examples
///
/// ```
/// let x = example();
/// ```
pub fn example() {}
```

### User Documentation

Update relevant `.md` files:
- `README.md` - Main project readme
- `QUICKSTART.md` - Getting started guide
- Database-specific guides

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create git tag: `git tag v0.x.0`
4. Push tag: `git push --tags`
5. GitHub Actions will build and publish

## Community

- GitHub Issues - Bug reports and feature requests
- GitHub Discussions - Questions and ideas
- Pull Requests - Code contributions

## Code of Conduct

- Be respectful and inclusive
- Provide constructive feedback
- Help others learn

## Questions?

- Open an [Issue](https://github.com/yourusername/dbview/issues)
- Start a [Discussion](https://github.com/yourusername/dbview/discussions)

---

**Thank you for contributing to DBView!** 🙏

