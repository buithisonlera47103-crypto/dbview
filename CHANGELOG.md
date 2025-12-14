# 更新日志

DBView 的所有重要变更都将记录在此文件中。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
本项目遵循 [语义化版本控制](https://semver.org/lang/zh-CN/spec/v2.0.0.html)。

## [未发布]

### 新增
- 初始发布准备
- 完整的文档支持
- 多平台 CI/CD 流程

## [0.1.0] - 2025-12-13 (计划中)

### 新增
- **多数据库支持**
  - SQLite 3.x 完整支持
  - PostgreSQL 9.0+ 支持（含 UUID, JSONB 等高级类型）
  - MySQL 5.7+/8.0+ 及 MariaDB 10.x+ 支持

- **终端用户界面 (TUI)**
  - 基于 ratatui 构建的精美界面
  - 4 种视图模式：表列表、详情、ER 图、帮助
  - Vim 风格导航 (j/k/g/G)
  - 分屏布局 (30%/70%)
  
- **搜索与过滤**
  - 实时表名过滤 (使用 `/`)
  - 匹配文本高亮
  - ESC 清除过滤
  
- **ER 图可视化**
  - ASCII 艺术风格的表结构框图
  - 外键关系箭头展示
  - 聚焦表模式
  - 架构概览模式

- **导出功能**
  - Mermaid ER 图 (GitHub/GitLab README 友好)
  - Markdown 文档表格
  - SQL DDL (Schema 重建语句)
  - JSON Schema 导出

- **智能分析**
  - 外键缺失索引检测
  - 重复索引检测
  - 依赖树计算
  - 循环依赖检测

- **只读安全**
  - 100% 只读操作
  - 生产环境数据库安全
  - 仅查询系统表

### 技术特性
- 使用 Rust 编写，确保高性能与安全性
- 基于 tokio 的 Async/await 异步处理
- 跨平台支持：Linux, macOS, Windows
- 静态二进制文件 (无运行时依赖)
- 全面的错误处理

### 文档
- 快速开始指南
- 数据库特定配置指南 (PostgreSQL, MySQL)
- 测试文档
- 贡献指南
- 示例代码与演示

### 开发工具
- 多数据库 Docker 测试套件
- Schema 导出示例
- 分析演示工具
- 自动化验证脚本

## 开发时间线

- **第 1 周** (12月13日): SQLite 支持 + 基础 TUI + ER 图
- **第 2 周** (12月13日): PostgreSQL + MySQL + 搜索 + 多面板
- **第 3 周** (12月13日): 导出 + 分析 + 高级功能
- **第 4 周** (计划中): 文档 + 打包 + 发布

---

[未发布]: https://github.com/buithisonlera47103-crypto/dbview/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/buithisonlera47103-crypto/dbview/releases/tag/v0.1.0
