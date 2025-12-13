# Database Schema: demo

## Summary

| Table | Columns | Primary Key | Foreign Keys | Indexes | Rows |
|-------|---------|-------------|--------------|---------|------|
| comments | 5 | id | 2 | 2 | 4 |
| post_tags | 2 | post_id, tag_id | 2 | 1 | 4 |
| posts | 6 | id | 1 | 1 | 3 |
| tags | 2 | id | 0 | 1 | 3 |
| users | 5 | id | 0 | 2 | 3 |

---

## Table Details

### `comments`

**Row count**: 4

#### Columns

| Column | Type | Nullable | Default | Constraints |
|--------|------|----------|---------|-------------|
| `id` | INTEGER | YES | - | PRIMARY KEY |
| `post_id` | INTEGER | NO | - | - |
| `user_id` | INTEGER | NO | - | - |
| `content` | TEXT | NO | - | - |
| `created_at` | DATETIME | YES | CURRENT_TIMESTAMP | - |

#### Foreign Keys

| Column | References | On Delete | On Update |
|--------|------------|-----------|-------|
| `user_id` | `users`.`id` | - | - |
| `post_id` | `posts`.`id` | - | - |

#### Indexes

| Name | Columns | Unique | Type |
|------|---------|--------|------|
| `idx_comments_user_id` | user_id | NO | BTree |
| `idx_comments_post_id` | post_id | NO | BTree |

---

### `post_tags`

**Row count**: 4

#### Columns

| Column | Type | Nullable | Default | Constraints |
|--------|------|----------|---------|-------------|
| `post_id` | INTEGER | NO | - | PRIMARY KEY |
| `tag_id` | INTEGER | NO | - | PRIMARY KEY |

#### Foreign Keys

| Column | References | On Delete | On Update |
|--------|------------|-----------|-------|
| `tag_id` | `tags`.`id` | - | - |
| `post_id` | `posts`.`id` | - | - |

#### Indexes

| Name | Columns | Unique | Type |
|------|---------|--------|------|
| `sqlite_autoindex_post_tags_1` | post_id, tag_id | YES | BTree |

---

### `posts`

**Row count**: 3

#### Columns

| Column | Type | Nullable | Default | Constraints |
|--------|------|----------|---------|-------------|
| `id` | INTEGER | YES | - | PRIMARY KEY |
| `user_id` | INTEGER | NO | - | - |
| `title` | VARCHAR(200) | NO | - | - |
| `content` | TEXT | YES | - | - |
| `published_at` | DATETIME | YES | - | - |
| `view_count` | INTEGER | YES | 0 | - |

#### Foreign Keys

| Column | References | On Delete | On Update |
|--------|------------|-----------|-------|
| `user_id` | `users`.`id` | - | - |

#### Indexes

| Name | Columns | Unique | Type |
|------|---------|--------|------|
| `idx_posts_user_id` | user_id | NO | BTree |

---

### `tags`

**Row count**: 3

#### Columns

| Column | Type | Nullable | Default | Constraints |
|--------|------|----------|---------|-------------|
| `id` | INTEGER | YES | - | PRIMARY KEY |
| `name` | VARCHAR(50) | NO | - | - |

#### Indexes

| Name | Columns | Unique | Type |
|------|---------|--------|------|
| `sqlite_autoindex_tags_1` | name | YES | BTree |

---

### `users`

**Row count**: 3

#### Columns

| Column | Type | Nullable | Default | Constraints |
|--------|------|----------|---------|-------------|
| `id` | INTEGER | YES | - | PRIMARY KEY |
| `username` | VARCHAR(50) | NO | - | - |
| `email` | VARCHAR(100) | NO | - | - |
| `created_at` | DATETIME | YES | CURRENT_TIMESTAMP | - |
| `is_active` | BOOLEAN | YES | 1 | - |

#### Indexes

| Name | Columns | Unique | Type |
|------|---------|--------|------|
| `idx_users_email` | email | YES | BTree |
| `sqlite_autoindex_users_1` | username | YES | BTree |

---

## Relationships

- `comments`.`user_id` → `users`.`id` (N:1)
- `comments`.`post_id` → `posts`.`id` (N:1)
- `post_tags`.`tag_id` → `tags`.`id` (N:1)
- `post_tags`.`post_id` → `posts`.`id` (N:1)
- `posts`.`user_id` → `users`.`id` (N:1)
