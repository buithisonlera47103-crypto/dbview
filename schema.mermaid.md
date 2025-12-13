```mermaid
erDiagram
    comments {
        INTEGER id PK
        INTEGER post_id "NOT NULL"
        INTEGER user_id "NOT NULL"
        TEXT content "NOT NULL"
        DATETIME created_at
    }
    post_tags {
        INTEGER post_id PK "NOT NULL"
        INTEGER tag_id PK "NOT NULL"
    }
    posts {
        INTEGER id PK
        INTEGER user_id "NOT NULL"
        VARCHAR(200) title "NOT NULL"
        TEXT content
        DATETIME published_at
        INTEGER view_count
    }
    tags {
        INTEGER id PK
        VARCHAR(50) name "NOT NULL"
    }
    users {
        INTEGER id PK
        VARCHAR(50) username "NOT NULL"
        VARCHAR(100) email "NOT NULL"
        DATETIME created_at
        BOOLEAN is_active
    }

    comments }o--|| users : "user_id"
    comments }o--|| posts : "post_id"
    post_tags }o--|| tags : "tag_id"
    post_tags }o--|| posts : "post_id"
    posts }o--|| users : "user_id"
```
