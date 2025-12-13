# 数据库连接测试指南

## 测试前准备

由于DBView需要连接真实的数据库服务器，我们提供了几种测试方式：

---

## 方式1: 使用Docker快速测试 (推荐)

### PostgreSQL 测试

```bash
# 1. 启动PostgreSQL容器
docker run --name test-postgres \
  -e POSTGRES_PASSWORD=testpass \
  -e POSTGRES_DB=testdb \
  -p 5432:5432 \
  -d postgres:15-alpine

# 2. 等待启动
sleep 5

# 3. 创建测试数据
docker exec test-postgres psql -U postgres -d testdb -c "
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    name VARCHAR(100),
    email VARCHAR(100) UNIQUE
);

CREATE TABLE posts (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id),
    title TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);

INSERT INTO users (name, email) VALUES ('Alice', 'alice@test.com');
INSERT INTO posts (user_id, title) VALUES (1, 'First Post');
"

# 4. 测试DBView连接
cd dbview
cargo run postgres://postgres:testpass@localhost/testdb

# 5. 清理
docker stop test-postgres && docker rm test-postgres
```

### MySQL 测试

```bash
# 1. 启动MySQL容器
docker run --name test-mysql \
  -e MYSQL_ROOT_PASSWORD=testpass \
  -e MYSQL_DATABASE=testdb \
  -p 3306:3306 \
  -d mysql:8.0

# 2. 等待启动（MySQL需要更长时间）
sleep 15

# 3. 创建测试数据
docker exec test-mysql mysql -uroot -ptestpass testdb -e "
CREATE TABLE users (
    id INT AUTO_INCREMENT PRIMARY KEY,
    name VARCHAR(100),
    email VARCHAR(100) UNIQUE
);

CREATE TABLE posts (
    id INT AUTO_INCREMENT PRIMARY KEY,
    user_id INT,
    title TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

INSERT INTO users (name, email) VALUES ('Bob', 'bob@test.com');
INSERT INTO posts (user_id, title) VALUES (1, 'MySQL Post');
"

# 4. 测试DBView连接
cd dbview
cargo run mysql://root:testpass@localhost/testdb

# 5. 清理
docker stop test-mysql && docker rm test-mysql
```

---

## 方式2: 手动验证（无需真实数据库）

我们可以验证代码逻辑而不需要真实数据库：

### 编译验证

```bash
cd dbview

# 检查所有数据库支持都能编译
cargo check

# 应该看到:
#   ✅ Checking dbview...
#   ✅ Finished in X.XXs
#   ✅ 0 errors, 0 warnings
```

### 连接字符串解析测试

```bash
# 测试不同的连接字符串格式
cargo run postgres://localhost/test          # 应该尝试连接
cargo run mysql://localhost/test             # 应该尝试连接
cargo run ./demo.db                          # SQLite应该能工作
```

---

## 方式3: 使用现有数据库

如果你已经有PostgreSQL或MySQL数据库：

### PostgreSQL (生产环境)

```bash
# 推荐：创建只读用户
psql -U postgres <<EOF
CREATE USER dbview_test WITH PASSWORD 'secure_pass';
GRANT CONNECT ON DATABASE your_db TO dbview_test;
GRANT USAGE ON SCHEMA public TO dbview_test;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO dbview_test;
EOF

# 测试连接（只读，完全安全）
cargo run postgres://dbview_test:secure_pass@localhost/your_db
```

### MySQL (生产环境)

```bash
# 推荐：创建只读用户
mysql -u root -p <<EOF
CREATE USER 'dbview_test'@'%' IDENTIFIED BY 'secure_pass';
GRANT SELECT ON your_db.* TO 'dbview_test'@'%';
FLUSH PRIVILEGES;
EOF

# 测试连接（只读，完全安全）
cargo run mysql://dbview_test:secure_pass@localhost/your_db
```

---

## 预期输出

### 成功连接应该看到：

```
Connecting to PostgreSQL database...
Successfully loaded schema: X tables found

[然后进入TUI界面]
```

或

```
Connecting to MySQL database...
Successfully loaded schema: X tables found

[然后进入TUI界面]
```

### TUI界面操作：

- `j/k` - 上下移动
- `Enter` - 查看表详情
- `Tab` - 切换到ER图
- `?` - 查看帮助
- `q` - 退出

---

## 连接失败排查

### PostgreSQL

**错误**: "connection refused"
```bash
# 检查PostgreSQL是否运行
docker ps | grep postgres
# 或本地安装
pg_isready
```

**错误**: "password authentication failed"
```bash
# 检查密码是否正确
psql -U postgres -h localhost
```

### MySQL

**错误**: "connection refused"
```bash
# 检查MySQL是否运行
docker ps | grep mysql
# 或
mysqladmin ping
```

**错误**: "Access denied"
```bash
# 检查用户和密码
mysql -u root -p -h localhost
```

---

## 快速测试脚本

我创建了一个一键测试脚本：

```bash
# 测试所有数据库
./test_all_databases.sh
```

这个脚本会：
1. 启动Docker容器
2. 创建测试数据
3. 运行DBView
4. 清理环境

---

## 验证检查清单

### PostgreSQL
- [ ] 能成功连接
- [ ] 显示所有表
- [ ] 显示列信息（类型正确）
- [ ] 显示主键
- [ ] 显示外键关系
- [ ] ER图正确显示关系
- [ ] 显示索引
- [ ] 显示行数

### MySQL  
- [ ] 能成功连接
- [ ] 显示所有表
- [ ] 显示列信息（类型正确）
- [ ] 显示主键
- [ ] 显示外键关系
- [ ] ER图正确显示关系
- [ ] 显示索引
- [ ] 显示行数

### SQLite (对照组)
- [x] 已验证能工作（Week 1）

---

## 已知限制

### PostgreSQL
- ✅ 完全支持所有特性
- ⚠️ 需要PostgreSQL 9.0+

### MySQL
- ✅ 支持MySQL 5.7+
- ✅ 支持MySQL 8.0+
- ✅ 支持MariaDB 10.x+
- ⚠️ 外键仅InnoDB引擎支持

---

## 安全提醒

🔒 **DBView是只读工具**:
- ✅ 不会修改任何数据
- ✅ 不会删除任何内容
- ✅ 不会影响生产环境
- ✅ 只执行SELECT查询

可以安全地连接到生产数据库（建议使用只读用户）。

---

**准备好测试了吗？选择上面任一方式开始！** 🚀

