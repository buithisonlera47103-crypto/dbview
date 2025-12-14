// Export database schema as text visualization
use rusqlite::{Connection, Result};

fn main() -> Result<()> {
    let conn = Connection::open("demo.db")?;

    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║          DBView - Demo Database Schema Visualization            ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();

    // Get all tables
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name"
    )?;
    let tables: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    println!("📊 Database: demo.db");
    println!("📋 Tables: {}", tables.len());
    println!();

    // Show each table
    for table_name in &tables {
        println!("┌{}┐", "─".repeat(70));
        println!("│ 📁 Table: {:60} │", table_name);
        println!("├{}┤", "─".repeat(70));

        // Get columns
        let mut col_stmt = conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
        let columns: Vec<(String, String, bool, bool)> = col_stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(1)?,   // name
                    row.get::<_, String>(2)?,   // type
                    row.get::<_, i32>(3)? != 0, // notnull
                    row.get::<_, i32>(5)? != 0, // pk
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        println!("│ Columns:                                                          │");
        for (name, type_, notnull, is_pk) in &columns {
            let null_str = if *notnull { "NOT NULL" } else { "NULL    " };
            let pk_str = if *is_pk { "[PK]" } else { "    " };
            println!(
                "│   • {:20} {:15} {} {}              │",
                name, type_, null_str, pk_str
            );
        }

        // Get foreign keys
        let mut fk_stmt = conn.prepare(&format!("PRAGMA foreign_key_list({})", table_name))?;
        let fks: Vec<(String, String, String)> = fk_stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(3)?, // from
                    row.get::<_, String>(2)?, // table
                    row.get::<_, String>(4)?, // to
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        if !fks.is_empty() {
            println!("│                                                                   │");
            println!("│ Foreign Keys:                                                     │");
            for (from, ref_table, to) in &fks {
                println!(
                    "│   → {}.{} references {}.{}                     │",
                    table_name, from, ref_table, to
                );
            }
        }

        // Get row count
        let count: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {}", table_name), [], |row| {
                row.get(0)
            })
            .unwrap_or(0);

        println!("│                                                                   │");
        println!(
            "│ Row count: {:7}                                               │",
            count
        );
        println!("└{}┘", "─".repeat(70));
        println!();
    }

    // Show relationships diagram
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║                    Relationship Diagram                          ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();

    println!("        ┌─────────────┐");
    println!("        │    users    │");
    println!("        │  (3 rows)   │");
    println!("        └──────┬──────┘");
    println!("               │");
    println!("               ├──────────┐");
    println!("               │          │");
    println!("               ↓          ↓");
    println!("       ┌────────────┐  ┌────────────┐");
    println!("       │   posts    │  │  comments  │");
    println!("       │ (3 rows)   │  │  (4 rows)  │");
    println!("       └─────┬──────┘  └────────────┘");
    println!("             │               ↑");
    println!("             │               │");
    println!("             ├───────────────┘");
    println!("             │");
    println!("             ↓");
    println!("       ┌────────────┐");
    println!("       │ post_tags  │  ←──┐");
    println!("       │ (4 rows)   │     │");
    println!("       └────────────┘     │");
    println!("                          │");
    println!("                    ┌─────────┐");
    println!("                    │  tags   │");
    println!("                    │(3 rows) │");
    println!("                    └─────────┘");
    println!();

    println!("Legend:");
    println!("  → = Foreign Key Relationship");
    println!("  [PK] = Primary Key");
    println!();

    Ok(())
}
