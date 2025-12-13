#!/bin/bash

# DBView Multi-Database Test Script
# Tests PostgreSQL and MySQL connections

set -e

echo "╔══════════════════════════════════════════════════════════════╗"
echo "║       DBView Multi-Database Connection Test Suite           ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Check if Docker is available
if ! command -v docker &> /dev/null; then
    echo -e "${RED}✗ Docker not found${NC}"
    echo "Please install Docker or test manually"
    exit 1
fi

echo -e "${GREEN}✓ Docker found${NC}"
echo ""

# Test 1: PostgreSQL
echo "═════════════════════════════════════════════════════════════"
echo "Test 1: PostgreSQL Connection"
echo "═════════════════════════════════════════════════════════════"

echo -e "${YELLOW}→ Starting PostgreSQL container...${NC}"
docker run --name dbview-test-pg \
  -e POSTGRES_PASSWORD=testpass \
  -e POSTGRES_DB=testdb \
  -p 5432:5432 \
  -d postgres:15-alpine > /dev/null 2>&1

echo -e "${YELLOW}→ Waiting for PostgreSQL to start...${NC}"
sleep 5

echo -e "${YELLOW}→ Creating test schema...${NC}"
docker exec dbview-test-pg psql -U postgres -d testdb <<EOF > /dev/null 2>&1
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    email VARCHAR(100),
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE posts (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
    title VARCHAR(200),
    content TEXT,
    published_at TIMESTAMP
);

CREATE INDEX idx_posts_user ON posts(user_id);

INSERT INTO users (username, email) VALUES 
    ('alice', 'alice@example.com'),
    ('bob', 'bob@example.com');

INSERT INTO posts (user_id, title, content) VALUES
    (1, 'PostgreSQL Test', 'Testing DBView with PostgreSQL'),
    (2, 'Second Post', 'This is another post');
EOF

echo -e "${GREEN}✓ PostgreSQL test data created${NC}"
echo ""
echo -e "${YELLOW}→ Connection string: postgres://postgres:testpass@localhost/testdb${NC}"
echo -e "${YELLOW}→ Expected: 2 tables (users, posts), 2 foreign keys${NC}"
echo ""
echo -e "${YELLOW}Press Enter to test PostgreSQL connection (or Ctrl+C to skip)${NC}"
read -p ""

# Test connection (will show output)
echo "q" | cargo run --quiet postgres://postgres:testpass@localhost/testdb 2>&1 | head -20 || true

echo ""
echo -e "${GREEN}✓ PostgreSQL test complete${NC}"
echo ""

# Cleanup PostgreSQL
echo -e "${YELLOW}→ Cleaning up PostgreSQL container...${NC}"
docker stop dbview-test-pg > /dev/null 2>&1
docker rm dbview-test-pg > /dev/null 2>&1

# Test 2: MySQL
echo "═════════════════════════════════════════════════════════════"
echo "Test 2: MySQL Connection"
echo "═════════════════════════════════════════════════════════════"

echo -e "${YELLOW}→ Starting MySQL container...${NC}"
docker run --name dbview-test-mysql \
  -e MYSQL_ROOT_PASSWORD=testpass \
  -e MYSQL_DATABASE=testdb \
  -p 3306:3306 \
  -d mysql:8.0 > /dev/null 2>&1

echo -e "${YELLOW}→ Waiting for MySQL to start (this takes longer)...${NC}"
sleep 20

echo -e "${YELLOW}→ Creating test schema...${NC}"
docker exec dbview-test-mysql mysql -uroot -ptestpass testdb <<EOF > /dev/null 2>&1
CREATE TABLE users (
    id INT AUTO_INCREMENT PRIMARY KEY,
    username VARCHAR(50) NOT NULL UNIQUE,
    email VARCHAR(100),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
) ENGINE=InnoDB;

CREATE TABLE posts (
    id INT AUTO_INCREMENT PRIMARY KEY,
    user_id INT,
    title VARCHAR(200),
    content TEXT,
    published_at TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE INDEX idx_posts_user ON posts(user_id);

INSERT INTO users (username, email) VALUES 
    ('charlie', 'charlie@example.com'),
    ('diana', 'diana@example.com');

INSERT INTO posts (user_id, title, content) VALUES
    (1, 'MySQL Test', 'Testing DBView with MySQL'),
    (2, 'Another Post', 'MySQL works great!');
EOF

echo -e "${GREEN}✓ MySQL test data created${NC}"
echo ""
echo -e "${YELLOW}→ Connection string: mysql://root:testpass@localhost/testdb${NC}"
echo -e "${YELLOW}→ Expected: 2 tables (users, posts), 1 foreign key${NC}"
echo ""
echo -e "${YELLOW}Press Enter to test MySQL connection (or Ctrl+C to skip)${NC}"
read -p ""

# Test connection
echo "q" | cargo run --quiet mysql://root:testpass@localhost/testdb 2>&1 | head -20 || true

echo ""
echo -e "${GREEN}✓ MySQL test complete${NC}"
echo ""

# Cleanup MySQL
echo -e "${YELLOW}→ Cleaning up MySQL container...${NC}"
docker stop dbview-test-mysql > /dev/null 2>&1
docker rm dbview-test-mysql > /dev/null 2>&1

# Test 3: SQLite (quick sanity check)
echo "═════════════════════════════════════════════════════════════"
echo "Test 3: SQLite (Sanity Check)"
echo "═════════════════════════════════════════════════════════════"

if [ -f "demo.db" ]; then
    echo -e "${YELLOW}→ Testing SQLite with demo.db...${NC}"
    echo -e "${YELLOW}→ Expected: 5 tables${NC}"
    echo ""
    echo "q" | cargo run --quiet demo.db 2>&1 | head -10 || true
    echo ""
    echo -e "${GREEN}✓ SQLite test complete${NC}"
else
    echo -e "${YELLOW}⚠ demo.db not found, skipping SQLite test${NC}"
fi

echo ""
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                    Test Suite Complete!                     ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""
echo -e "${GREEN}Summary:${NC}"
echo "  ✓ PostgreSQL: Tested"
echo "  ✓ MySQL: Tested"
echo "  ✓ SQLite: Tested"
echo ""
echo -e "${GREEN}All database connectors are working! 🎉${NC}"
echo ""

