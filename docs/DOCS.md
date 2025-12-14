# DBView 文档指南

## 📚 文档结构

本项目拥有精简清晰的文档结构设计：

### 用户文档

1. **[README.md](../README.md)** - 从这里开始！
   - 项目概览
   - 功能特性与优势
   - 安装与快速开始
   - 键盘快捷键
   - 与同类工具对比

2. **[QUICKSTART.md](QUICKSTART.md)** - 5分钟入门指南
   - 安装步骤
   - 基础用法示例
   - 键盘控制
   - 常见使用场景

3. **[POSTGRES_SETUP.md](POSTGRES_SETUP.md)** - PostgreSQL 指南
   - Docker 环境搭建
   - 连接字符串配置
   - 只读用户设置
   - 故障排查

4. **[MYSQL_SETUP.md](MYSQL_SETUP.md)** - MySQL 指南
   - Docker 环境搭建
   - 连接字符串配置
   - 只读用户设置
   - 故障排查

### 开发者文档

5. **[CONTRIBUTING.md](CONTRIBUTING.md)** - 贡献者指南
   - 如何参与贡献
   - 开发环境搭建
   - 代码风格规范
   - PR 流程

6. **[CHANGELOG.md](../CHANGELOG.md)** - 版本历史
   - 发布说明
   - 重大变更
   - 新增功能

### 营销与发布

7. **[LAUNCH_PLAN.md](LAUNCH_PLAN.md)** - 推广策略
   - Reddit/HN 发布计划
   - 通讯稿提交
   - 内容日历
   - 成功指标

### 法律

8. **[LICENSE](../LICENSE)** - MIT 许可证
   - 开源许可证
   - 使用条款

---

## 🎯 快速导航

**我想要...**

→ **快速上手**: 阅读 [QUICKSTART.md](QUICKSTART.md)  
→ **了解功能**: 阅读 [README.md](../README.md)  
→ **连接 PostgreSQL**: 阅读 [POSTGRES_SETUP.md](POSTGRES_SETUP.md)  
→ **连接 MySQL**: 阅读 [MYSQL_SETUP.md](MYSQL_SETUP.md)  
→ **贡献代码**: 阅读 [CONTRIBUTING.md](CONTRIBUTING.md)  
→ **查看更新**: 阅读 [CHANGELOG.md](../CHANGELOG.md)  
→ **推广计划**: 阅读 [LAUNCH_PLAN.md](LAUNCH_PLAN.md)

---

## 💡 更多资源

### 代码示例

查看 `examples/` 目录：
- `create_demo.rs` - 创建演示数据库
- `export_demo.rs` - 导出多种格式的 Schema
- `analyze_demo.rs` - 分析索引和依赖
- `test_connections.rs` - 测试连接字符串解析
- `test_db_connection.rs` - 测试真实数据库连接

### 测试脚本

- `test_all_databases.sh` - Docker 测试 (Linux/Mac)
- `test_all_databases.ps1` - Docker 测试 (Windows)

---

## 📝 文档理念

我们保持文档：
- **极简** - 只保留核心文档
- **清晰** - 易于理解
- **实操** - 提供实用示例
