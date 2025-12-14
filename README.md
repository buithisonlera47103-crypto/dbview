# DBView 🔍

> **精美的终端数据库结构可视化工具**

[![CI](https://github.com/Magic77Moon/dbview/workflows/CI/badge.svg)](https://github.com/Magic77Moon/dbview/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/dbview.svg)](https://crates.io/crates/dbview)

**DBView** 是一款极速的 TUI（终端用户界面）工具，用于可视化和分析数据库结构。告别沉重的 GUI 工具和复杂的 SQL 查询——只需指向您的数据库，即可通过 Vim 风格的按键进行探索。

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

## ✨ 功能特性

- 🚀 **极速启动** - Rust 编写，启动时间 <100ms
- 🎨 **精美 TUI** - 现代终端界面，支持 Vim 风格导航
- 🔌 **多数据库支持** - 支持 SQLite, PostgreSQL, MySQL/MariaDB
- 📊 **ER 图可视化** - 以 ASCII 艺术形式直观展示表关系
- 🔍 **智能搜索** - 使用 `/` 实时过滤表名
- 📤 **导出功能** - 支持导出为 Mermaid, Markdown, SQL DDL, JSON
- 🔎 **索引分析** - 发现缺失或重复的索引
- 🌳 **依赖树** - 提供安全的删除顺序建议，检测循环依赖
- 🔒 **只读模式** - 对生产环境数据库 100% 安全
- 💾 **零配置** - 开箱即用

## 🚀 快速开始

### 安装

```bash
# 从 crates.io 安装 (即将推出)
cargo install dbview

# 从源码安装
git clone https://github.com/buithisonlera47103-crypto/dbview
cd dbview
cargo install --path .

# 或者直接运行
cargo build --release
./target/release/dbview
```

### 使用方法

```bash
# SQLite
dbview ./database.db

# PostgreSQL
dbview postgres://user:password@localhost/dbname

# MySQL
dbview mysql://user:password@localhost/dbname
```

## 📖 演示

### 1. 浏览表结构

使用 `j/k` 导航，`/` 搜索，`Enter` 查看详情：

```
Tables (5 total, 2 filtered)
  users (5 columns)
  posts (6 columns)      ← 选中
  
Press Tab to see details →
```

### 2. 查看 Schema 详情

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

### 3. 关系可视化

```
┌──────────────┐           ┌──────────────────┐           ┌──────────────┐
│    users     │           │      posts       │           │   comments   │
├──────────────┤           ├──────────────────┤           ├──────────────┤
│ id       ────┼─────┐     │ id           ────┼─────┐     │ id           │
│ name         │     └─────┼▶user_id          │     └─────┼▶post_id      │
└──────────────┘           │ title            │           │ content      │
                           └──────────────────┘           └──────────────┘
```

### 4. 导出 Schema

```bash
# 在 TUI 中按 'e' 导出
# 或使用命令行:
dbview demo.db --export mermaid > schema.mermaid.md
```

## 🎯 核心功能

### 多数据库支持

| 数据库 | 状态 | 版本 | 说明 |
|----------|--------|---------|-------|
| SQLite | ✅ | 3.x | 完整支持 |
| PostgreSQL | ✅ | 9.0+ | 支持 UUID, JSONB, 数组 |
| MySQL | ✅ | 5.7+, 8.0+ | 支持 InnoDB 外键 |
| MariaDB | ✅ | 10.x+ | 兼容 MySQL |

### 智能分析

- **缺失索引检测** - 发现没有索引的外键
- **重复索引检测** - 消除冗余索引
- **依赖分析** - 理解表之间的关系
- **循环引用检测** - 识别有问题的循环依赖

### 导出格式

- **Mermaid** - 嵌入 GitHub/GitLab README
- **Markdown** - 生成完整的文档表格
- **SQL DDL** - 用于重建 Schema
- **JSON** - 机器可读的 Schema 格式

## ⌨️ 快捷键

### 导航
- `j` / `↓` - 向下移动
- `k` / `↑` - 向上移动
- `g` - 跳转到第一张表
- `G` - 跳转到最后一张表
- `PgUp` / `PgDn` - 翻页

### 视图
- `Tab` / `Space` - 切换视图模式
- `Enter` - 查看表详情
- `?` - 显示帮助

### 搜索
- `/` - 进入搜索模式
- `ESC` - 退出搜索 / 清除过滤器

### 通用
- `q` - 退出
- `Ctrl+C` - 强制退出

## 🔒 安全性

**DBView 是 100% 只读的：**
- ✅ 无 `INSERT`, `UPDATE`, `DELETE` 操作
- ✅ 仅查询 `information_schema` 和系统表
- ✅ 可安全用于生产环境数据库
- ✅ 建议使用只读用户账号

```bash
# 创建只读用户 (PostgreSQL)
CREATE USER dbview_reader WITH PASSWORD 'xxx';
GRANT SELECT ON ALL TABLES IN SCHEMA public TO dbview_reader;

# 安全连接
dbview postgres://dbview_reader:xxx@localhost/production
```

## 📊 性能表现

| 指标 | 数值 | 说明 |
|--------|-------|-------|
| 二进制大小 | 2.9 MB | 完全静态链接 |
| 启动时间 | <100ms | SQLite |
| 内存占用 | ~5-10 MB | 轻量级 |
| 数据库规模 | 测试过 1000+ 表 | 懒加载机制 |

## 🛠️ 开发指南

```bash
# 运行测试
cargo test

# 运行 clippy
cargo clippy

# 格式化代码
cargo fmt

# 使用演示数据库运行
cargo run --example create_demo
cargo run demo.db
```

## 🤝 贡献指南

欢迎贡献代码！请查看 [CONTRIBUTING.md](docs/CONTRIBUTING.md) 了解详情。

## 📝 文档

- [快速开始指南](docs/QUICKSTART.md)
- [PostgreSQL 设置](docs/POSTGRES_SETUP.md)
- [MySQL 设置](docs/MYSQL_SETUP.md)
- [贡献指南](docs/CONTRIBUTING.md)
- [发布计划](docs/LAUNCH_PLAN.md)

## 📜 许可证

MIT License - 详见 [LICENSE](LICENSE) 文件

## 🌟 为什么选择 DBView?

### 对比 GUI 工具 (DBeaver, pgAdmin)
- ✅ 启动更快 (<100ms vs 10s+)
- ✅ 更轻量 (3MB vs 200MB+)
- ✅ 终端原生 (SSH 友好)
- ✅ Vim 快捷键

### 对比 CLI 工具 (psql, mysql)
- ✅ 可视化 ER 图
- ✅ 交互式导航
- ✅ 无需熟练掌握 SQL
- ✅ 跨数据库兼容

### 对比 Schema 导出工具
- ✅ 实时探索
- ✅ 多种导出格式
- ✅ 分析与建议
- ✅ 精美的可视化

## 🎯 路线图

- [x] SQLite 支持
- [x] PostgreSQL 支持
- [x] MySQL 支持
- [x] ER 图可视化
- [x] 搜索/过滤
- [x] 导出 (Mermaid, Markdown, SQL)
- [x] 索引分析
- [x] 依赖检测
- [ ] SQL Server 支持
- [ ] Oracle 支持
- [ ] 交互式查询构建器
- [ ] Schema 差异对比工具

## ⭐ Star 历史

[![Star History Chart](https://api.star-history.com/svg?repos=Magic77Moon/dbview&type=Date)](https://star-history.com/#Magic77Moon/dbview&Date)

## 🙏 致谢

构建于：
- [Rust](https://www.rust-lang.org/) - 系统编程语言
- [ratatui](https://github.com/ratatui-org/ratatui) - 终端 UI 框架
- [tokio](https://tokio.rs/) - 异步运行时

---

**由 DBView 社区用 ❤️ 制作**

如果您觉得 DBView 有用，请在 GitHub 上给我们一颗 ⭐！
