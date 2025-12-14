# 贡献指南

感谢您有兴趣为 DBView 做贡献！🎉

## 快速开始

1. Fork 本仓库
2. 克隆您的 Fork: `git clone https://github.com/Magic77Moon/dbview`
3. 创建分支: `git checkout -b feature/amazing-feature`
4. 进行修改
5. 测试: `cargo test && cargo clippy`
6. 提交: `git commit -m 'Add amazing feature'`
7. 推送: `git push origin feature/amazing-feature`
8. 提交 Pull Request

## 开发环境设置

### 前置条件

- Rust 1.70+ (`rustup update`)
- Docker (用于数据库测试)

### 构建和运行

```bash
# Debug 构建
cargo build
cargo run demo.db

# Release 构建
cargo build --release

# 运行测试
cargo test

# 运行示例
cargo run --example create_demo
cargo run --example export_demo
```

### 使用 Docker 进行测试

```bash
# 测试所有数据库
./test_all_databases.sh  # Linux/Mac
.\test_all_databases.ps1  # Windows
```

## 代码风格

- 遵循 Rust 标准风格 (`cargo fmt`)
- 无编译器警告 (`cargo clippy`)
- 为新功能添加测试
- 为公共 API 添加文档

## 贡献领域

### 高优先级

- [ ] Oracle 数据库支持
- [ ] SQL Server 支持
- [ ] Schema 差异对比工具
- [ ] 自定义颜色主题
- [ ] 配置文件支持

### 中优先级

- [ ] 导出为 PlantUML
- [ ] 导出为 DOT/Graphviz
- [ ] 查询构建器
- [ ] 表数据预览
- [ ] 性能基准测试

### 适合新手的 Issue

- [ ] 添加更多快捷键
- [ ] 改进错误信息
- [ ] 添加单元测试
- [ ] 修复文档拼写错误
- [ ] 添加其他数据库的示例

## Pull Request 指南

### 提交前检查

- [ ] 代码无编译警告
- [ ] 所有测试通过
- [ ] 为新功能添加了测试
- [ ] 更新了文档
- [ ] 遵循代码风格指南

### PR 标题格式

```
feat: Add Oracle database support
fix: Correct PostgreSQL type mapping
docs: Update installation guide
test: Add MySQL integration tests
```

### PR 描述模板

```markdown
## Description
简要描述更改内容

## Type of Change
- [ ] Bug 修复
- [ ] 新功能
- [ ] 破坏性变更
- [ ] 文档更新

## Testing
您是如何测试的？

## Screenshots (如有)
```

## 架构概览

```
dbview/
├── src/
│   ├── db/          # 数据库连接器
│   ├── models/      # 数据结构
│   ├── tui/         # 终端 UI
│   ├── export/      # 导出格式
│   └── analyzer/    # Schema 分析
├── examples/        # 使用示例
└── tests/           # 集成测试
```

### 添加新数据库

1. 创建 `src/db/yourdb.rs`
2. 实现 `DatabaseConnector` trait
3. 添加到 `src/db/mod.rs`
4. 更新 `src/main.rs` 的 match 语句
5. 添加设置指南 (`YOURDB_SETUP.md`)
6. 添加测试

### 添加导出格式

1. 创建 `src/export/format.rs`
2. 实现导出函数
3. 添加到 `src/export/mod.rs`
4. 添加示例用法
5. 更新文档

## 测试

### 单元测试

```bash
cargo test
```

### 集成测试

```bash
# 创建测试数据库
cargo run --example create_demo

# 测试连接
cargo run demo.db
```

### 手动测试清单

- [ ] SQLite 连接正常
- [ ] PostgreSQL 连接正常
- [ ] MySQL 连接正常
- [ ] 导航正常 (j/k/g/G)
- [ ] 搜索正常 (/)
- [ ] 视图切换正常 (Tab)
- [ ] 导出正常 (所有格式)

## 文档

### 代码文档

```rust
/// 简要描述
///
/// # Examples
///
/// ```
/// let x = example();
/// ```
pub fn example() {}
```

### 用户文档

更新相关的 `.md` 文件：
- `README.md` - 主要项目说明
- `QUICKSTART.md` - 快速开始指南
- 特定数据库指南

## 发布流程

1. 更新 `Cargo.toml` 版本号
2. 更新 `CHANGELOG.md`
3. 创建 git tag: `git tag v0.x.0`
4. 推送 tag: `git push --tags`
5. GitHub Actions 将自动构建和发布

## 社区

- GitHub Issues - Bug 报告和功能请求
- GitHub Discussions - 提问和想法交流
- Pull Requests - 代码贡献

## 行为准则

- 尊重和包容
- 提供建设性反馈
- 帮助他人学习

## 有问题？

- 提交 [Issue](https://github.com/buithisonlera47103-crypto/dbview/issues)
- 发起 [Discussion](https://github.com/buithisonlera47103-crypto/dbview/discussions)

---

**感谢您为 DBView 做出的贡献！** 🙏
