# DBView 快速开始指南 🚀

## 5分钟上手

### 第一步：安装Rust（如果还没有）

```bash
# Linux/macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows
# 下载并运行: https://rustup.rs/
```

### 第二步：克隆项目

```bash
git clone https://github.com/buithisonlera47103-crypto/dbview
cd dbview
```

### 第三步：创建演示数据库

```bash
cargo run --example create_demo
```

输出:
```
✓ Demo database created successfully!
  - 5 tables created (users, posts, comments, tags, post_tags)
  - Sample data inserted
  - Foreign key relationships established

Run: cargo run demo.db
```

### 第四步：启动DBView

```bash
cargo run demo.db
```

---

## 🎮 键盘操作

### 基础导航
| 按键 | 功能 |
|------|------|
| `j` 或 `↓` | 下一个表 |
| `k` 或 `↑` | 上一个表 |
| `Enter` | 查看表详情 |
| `Tab` / `Space` | 切换视图模式 |
| `?` | 显示帮助 |
| `q` / `ESC` | 退出/返回 |
| `Ctrl+C` | 强制退出 |

### 视图模式

**模式1: 表列表**
```
┌─────────────────────────────────────────┐
│ DBView - demo (5 tables)                │
├─────────────────────────────────────────┤
│ 📋 Tables (j/k to navigate)             │
│                                         │
│  ▸ users (5 columns)                    │
│    posts (6 columns)                    │
│    comments (5 columns)                 │
│    tags (2 columns)                     │
│    post_tags (2 columns)                │
└─────────────────────────────────────────┘
```

**模式2: 表详情**
```
┌─────────────────────────────────────────┐
│ Table Details - users                   │
├─────────────────────────────────────────┤
│ Columns:                                │
│  • id - INTEGER NOT NULL [PK]           │
│  • username - VARCHAR(50) NOT NULL      │
│  • email - VARCHAR(100) NOT NULL        │
│  • created_at - DATETIME NULL           │
│  • is_active - BOOLEAN NULL             │
│                                         │
│ Foreign Keys:                           │
│  (none)                                 │
└─────────────────────────────────────────┘
```

**模式3: ER图**
```
┌─────────────────────────────────────────┐
│ ER Diagram - Focused on: posts          │
├─────────────────────────────────────────┤
│  ┌█████████████████┐                    │
│  │     posts       │                    │
│  ├█████████████████┤                    │
│  │ id              │                    │
│  │ user_id         │                    │
│  │ title           │                    │
│  └█████████████████┘                    │
│      ↓ FOREIGN KEY                      │
│  ┌─────────────────┐                    │
│  │     users       │                    │
│  ├─────────────────┤                    │
│  │ id              │                    │
│  │ username        │                    │
│  └─────────────────┘                    │
└─────────────────────────────────────────┘
```

---

## 📂 使用自己的数据库

### SQLite
```bash
cargo run path/to/your/database.db
```

### PostgreSQL (即将支持)
```bash
cargo run postgres://user:password@localhost/dbname
```

### MySQL (即将支持)
```bash
cargo run mysql://user:password@localhost/dbname
```

---

## 🛠️ 开发模式

### 运行测试
```bash
cargo test
```

### 格式化代码
```bash
cargo fmt
```

### 代码检查
```bash
cargo clippy
```

### 构建Release版本
```bash
cargo build --release
./target/release/dbview demo.db
```

---

## 💡 示例场景

### 场景1: 查看表结构
1. 启动 `cargo run demo.db`
2. 用 `j/k` 选择表
3. 按 `Enter` 查看详情
4. 查看列、类型、约束

### 场景2: 理解表关系
1. 启动应用
2. 选择有外键的表（如 `posts`）
3. 按 `Tab` 切换到ER图
4. 查看关系箭头

### 场景3: 浏览整个Schema
1. 启动应用
2. 按 `Tab` 两次到ER图
3. 查看Schema概览
4. 了解哪些表有关系

---

## ❓ 常见问题

**Q: 编译失败怎么办？**  
A: 确保Rust版本 >= 1.70，运行 `rustup update`

**Q: 找不到demo.db？**  
A: 先运行 `cargo run --example create_demo`

**Q: 如何退出应用？**  
A: 按 `q` 或 `ESC` 或 `Ctrl+C`

**Q: 支持哪些数据库？**  
A: 当前仅SQLite，PostgreSQL/MySQL即将推出

**Q: 可以修改数据吗？**  
A: 不可以，DBView是只读工具，保证数据安全

---

## 🎯 下一步

- 查看 [PROGRESS.md](PROGRESS.md) 了解开发计划
- 查看 [WEEK1_SUMMARY.md](WEEK1_SUMMARY.md) 了解技术细节
- Star项目支持开发 ⭐
- 提Issue反馈问题 🐛
- 提PR贡献代码 💪

---

**享受探索数据库的乐趣！** 🎉
