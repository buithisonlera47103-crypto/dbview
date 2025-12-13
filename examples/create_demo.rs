use rusqlite::{Connection, Result};

fn main() -> Result<()> {
    let conn = Connection::open("demo.db")?;

    // Create tables
    conn.execute_batch(
        r#"
        -- Users table
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username VARCHAR(50) NOT NULL UNIQUE,
            email VARCHAR(100) NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            is_active BOOLEAN DEFAULT 1
        );

        -- Posts table
        CREATE TABLE IF NOT EXISTS posts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            title VARCHAR(200) NOT NULL,
            content TEXT,
            published_at DATETIME,
            view_count INTEGER DEFAULT 0,
            FOREIGN KEY (user_id) REFERENCES users(id)
        );

        -- Comments table
        CREATE TABLE IF NOT EXISTS comments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            post_id INTEGER NOT NULL,
            user_id INTEGER NOT NULL,
            content TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (post_id) REFERENCES posts(id),
            FOREIGN KEY (user_id) REFERENCES users(id)
        );

        -- Tags table
        CREATE TABLE IF NOT EXISTS tags (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name VARCHAR(50) NOT NULL UNIQUE
        );

        -- Post-Tag junction table (many-to-many)
        CREATE TABLE IF NOT EXISTS post_tags (
            post_id INTEGER NOT NULL,
            tag_id INTEGER NOT NULL,
            PRIMARY KEY (post_id, tag_id),
            FOREIGN KEY (post_id) REFERENCES posts(id),
            FOREIGN KEY (tag_id) REFERENCES tags(id)
        );

        -- Create indexes
        CREATE INDEX IF NOT EXISTS idx_posts_user_id ON posts(user_id);
        CREATE INDEX IF NOT EXISTS idx_comments_post_id ON comments(post_id);
        CREATE INDEX IF NOT EXISTS idx_comments_user_id ON comments(user_id);
        CREATE UNIQUE INDEX IF NOT EXISTS idx_users_email ON users(email);
        "#,
    )?;

    // Insert sample data
    conn.execute_batch(
        r#"
        DELETE FROM post_tags;
        DELETE FROM comments;
        DELETE FROM posts;
        DELETE FROM tags;
        DELETE FROM users;

        INSERT INTO users (username, email) VALUES 
            ('alice', 'alice@example.com'),
            ('bob', 'bob@example.com'),
            ('charlie', 'charlie@example.com');

        INSERT INTO posts (user_id, title, content, view_count) VALUES
            (1, 'First Post', 'This is Alice''s first post', 42),
            (1, 'Second Post', 'Alice writes again', 15),
            (2, 'Bob''s Thoughts', 'Bob shares his ideas', 28);

        INSERT INTO comments (post_id, user_id, content) VALUES
            (1, 2, 'Great post Alice!'),
            (1, 3, 'Very interesting'),
            (2, 2, 'Looking forward to more'),
            (3, 1, 'Thanks for sharing Bob');

        INSERT INTO tags (name) VALUES ('tech'), ('life'), ('tutorial');

        INSERT INTO post_tags (post_id, tag_id) VALUES 
            (1, 1), (1, 3),
            (2, 2),
            (3, 1);
        "#,
    )?;

    println!("✓ Demo database created successfully!");
    println!("  - 5 tables created (users, posts, comments, tags, post_tags)");
    println!("  - Sample data inserted");
    println!("  - Foreign key relationships established");
    println!("\nRun: cargo run demo.db");

    Ok(())
}

