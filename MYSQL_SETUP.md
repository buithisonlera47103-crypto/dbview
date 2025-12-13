# MySQL 设置指南

## 快速测试 MySQL 支持

### 方法1: 使用 Docker (推荐)

```bash
# 启动MySQL容器
docker run --name dbview-mysql \
  -e MYSQL_ROOT_PASSWORD=password \
  -e MYSQL_DATABASE=testdb \
  -p 3306:3306 \
  -d mysql:8.0

# 等待MySQL启动
sleep 10

# 创建示例表
docker exec -i dbview-mysql mysql -uroot -ppassword testdb <<EOF
CREATE TABLE users (
    id INT AUTO_INCREMENT PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    email VARCHAR(100) NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE posts (
    id INT AUTO_INCREMENT PRIMARY KEY,
    user_id INT NOT NULL,
    title VARCHAR(200) NOT NULL,
    content TEXT,
    published_at TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

INSERT INTO users (username, email) VALUES 
    ('alice', 'alice@example.com'),
    ('bob', 'bob@example.com');

INSERT INTO posts (user_id, title, content) VALUES
    (1, 'First Post', 'Hello MySQL'),
    (2, 'Second Post', 'DBView works!');
EOF

# 使用 DBView 连接
cargo run mysql://root:password@localhost/testdb
```

### 方法2: 本地MySQL

如果你已经安装了MySQL:

```bash
# 创建测试数据库
mysql -u root -p <<EOF
CREATE DATABASE testdb;
USE testdb;
-- 然后运行上面的CREATE TABLE语句
EOF

# 连接
cargo run mysql://root:your_password@localhost/testdb
```

### 方法3: 使用现有数据库（只读）

**重要**: DBView是只读工具，不会修改你的数据

```bash
# 推荐：创建只读用户
mysql -u root -p <<EOF
CREATE USER 'dbview_reader'@'%' IDENTIFIED BY 'secure_password';
GRANT SELECT ON your_database.* TO 'dbview_reader'@'%';
FLUSH PRIVILEGES;
EOF

# 使用只读用户连接
cargo run mysql://dbview_reader:secure_password@localhost/your_database
```

## 连接字符串格式

```
mysql://[username[:password]@][host][:port][/database]
```

示例:
- `mysql://localhost/mydb` - 本地数据库，默认用户
- `mysql://root:password@localhost:3306/mydb` - 完整格式
- `mysql://user@remote-host/mydb` - 远程数据库
- `mysql://user:pass@localhost/mydb?ssl-mode=required` - 启用SSL

## 环境变量

MySQL也支持环境变量：

```bash
export MYSQL_HOST=localhost
export MYSQL_USER=root
export MYSQL_PWD=password
export MYSQL_DATABASE=testdb

# 然后使用简化连接
cargo run mysql://localhost/testdb
```

## 安全说明

✅ **DBView 完全只读**:
- 只执行 `SELECT` 和 `SHOW` 查询
- 查询 `information_schema` (只读视图)
- 不会修改任何数据
- 不会执行 `INSERT/UPDATE/DELETE/DROP`

推荐做法:
1. 为DBView创建专门的只读用户
2. 只授予 `SELECT` 权限
3. 限制访问特定数据库

## MySQL 特性支持

✅ 已支持:
- 所有标准数据类型
- AUTO_INCREMENT
- ENUM 和 SET 类型
- JSON类型
- 外键约束 (包括 ON DELETE/UPDATE)
- 索引 (PRIMARY, UNIQUE, INDEX)
- 主键和唯一约束

⚠️ 限制:
- 仅支持 InnoDB 表的外键
- MyISAM表可能不显示外键

## 故障排查

**连接失败**:
```bash
# 检查MySQL是否运行
mysqladmin ping

# 检查端口
netstat -an | grep 3306

# 测试连接
mysql -h localhost -u root -p
```

**权限错误**:
```sql
-- 授予必要权限
GRANT SELECT ON database_name.* TO 'your_user'@'localhost';
FLUSH PRIVILEGES;
```

**字符集问题**:
```bash
# 确保使用UTF-8
cargo run "mysql://user:pass@localhost/db?charset=utf8mb4"
```

## MySQL vs MariaDB

DBView同时支持MySQL和MariaDB：
- MySQL 5.7+ ✅
- MySQL 8.0+ ✅
- MariaDB 10.x+ ✅

连接方式相同：
```bash
cargo run mysql://user:pass@localhost/db
```

## 清理测试环境

```bash
# 停止并删除Docker容器
docker stop dbview-mysql
docker rm dbview-mysql
```

## 性能提示

对于大型数据库：
- DBView会查询每个表的行数，可能较慢
- 建议先在小型数据库上测试
- 考虑使用只读副本而非生产主库

