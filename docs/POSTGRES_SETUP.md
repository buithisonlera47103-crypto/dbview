# PostgreSQL 设置指南

## 快速测试 PostgreSQL 支持

### 方法1: 使用 Docker (推荐)

```bash
# 启动PostgreSQL容器
docker run --name dbview-postgres -e POSTGRES_PASSWORD=password -p 5432:5432 -d postgres:15

# 创建测试数据库
docker exec -it dbview-postgres psql -U postgres -c "CREATE DATABASE testdb;"

# 创建示例表
docker exec -it dbview-postgres psql -U postgres -d testdb <<EOF
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    email VARCHAR(100) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE posts (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id),
    title VARCHAR(200) NOT NULL,
    content TEXT,
    published_at TIMESTAMP
);

INSERT INTO users (username, email) VALUES 
    ('alice', 'alice@example.com'),
    ('bob', 'bob@example.com');

INSERT INTO posts (user_id, title, content) VALUES
    (1, 'First Post', 'Hello PostgreSQL'),
    (2, 'Second Post', 'DBView is great!');
EOF

# 使用 DBView 连接
cargo run postgres://postgres:password@localhost/testdb
```

### 方法2: 本地PostgreSQL

如果你已经安装了PostgreSQL:

```bash
# 创建测试数据库
createdb testdb

# 运行上面的SQL脚本
psql testdb < setup_test_data.sql

# 连接
cargo run postgres://your_username:your_password@localhost/testdb
```

### 方法3: 使用现有数据库（只读）

**重要**: DBView是只读工具，不会修改你的数据

```bash
# 推荐：创建只读用户
psql your_database <<EOF
CREATE USER dbview_reader WITH PASSWORD 'secure_password';
GRANT CONNECT ON DATABASE your_database TO dbview_reader;
GRANT USAGE ON SCHEMA public TO dbview_reader;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO dbview_reader;
EOF

# 使用只读用户连接
cargo run postgres://dbview_reader:secure_password@localhost/your_database
```

## 连接字符串格式

```
postgres://[username[:password]@][host][:port][/database][?param1=value1&...]
```

示例:
- `postgres://localhost/mydb` - 本地数据库，默认用户
- `postgres://user:pass@localhost:5432/mydb` - 完整格式
- `postgres://user@remote-host/mydb` - 远程数据库
- `postgres://user:pass@localhost/mydb?sslmode=require` - 启用SSL

## 环境变量

你也可以使用环境变量：

```bash
export PGHOST=localhost
export PGUSER=postgres
export PGPASSWORD=password
export PGDATABASE=testdb

# 然后简单地运行
cargo run postgres://
```

## 安全说明

✅ **DBView 完全只读**:
- 只执行 `SELECT` 查询
- 使用只读事务
- 不会修改任何数据
- 不会执行 `INSERT/UPDATE/DELETE/DROP`

推荐做法:
1. 为DBView创建专门的只读用户
2. 只授予 `SELECT` 权限
3. 不授予任何写权限

## PostgreSQL 特性支持

✅ 已支持:
- 所有标准数据类型
- 自增序列 (SERIAL, BIGSERIAL)
- UUID类型
- JSON/JSONB
- 数组类型识别
- 外键约束 (包括 ON DELETE/UPDATE)
- 索引类型 (BTree, Hash, GiST, GIN)
- 主键和唯一约束

## 故障排查

**连接失败**:
```bash
# 检查PostgreSQL是否运行
pg_isready

# 检查端口
netstat -an | grep 5432

# 测试连接
psql -U postgres -h localhost
```

**权限错误**:
```sql
-- 授予必要权限
GRANT SELECT ON ALL TABLES IN SCHEMA public TO your_user;
```

**SSL错误**:
```bash
# 禁用SSL（仅用于本地测试）
cargo run "postgres://user:pass@localhost/db?sslmode=disable"
```

## 清理测试环境

```bash
# 停止并删除Docker容器
docker stop dbview-postgres
docker rm dbview-postgres
```

