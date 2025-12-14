// Test database connection and schema extraction without TUI
// Usage: cargo run --example test_db_connection <connection_string>

use dbview::db::{connector::DatabaseConnector, parse_connection_string};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <connection_string>", args[0]);
        eprintln!();
        eprintln!("Examples:");
        eprintln!("  {} demo.db", args[0]);
        eprintln!("  {} postgres://user:pass@localhost/db", args[0]);
        eprintln!("  {} mysql://user:pass@localhost/db", args[0]);
        std::process::exit(1);
    }

    let conn_str = &args[1];

    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║        DBView Connection Test (Non-Interactive)             ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();

    // Parse connection string
    println!("→ Parsing connection string: {}", conn_str);
    let (db_type, parsed_conn) = parse_connection_string(conn_str)?;
    println!("✓ Database type: {}", db_type);
    println!();

    // Connect and extract schema
    println!("→ Connecting to {} database...", db_type);

    let database = match db_type {
        dbview::db::DatabaseType::SQLite => {
            let mut connector = dbview::db::sqlite::SQLiteConnector::new(parsed_conn);
            connector.connect().await?;
            connector.extract_schema().await?
        }
        dbview::db::DatabaseType::PostgreSQL => {
            let mut connector = dbview::db::postgres::PostgresConnector::new(parsed_conn);
            connector.connect().await?;
            connector.extract_schema().await?
        }
        dbview::db::DatabaseType::MySQL => {
            let mut connector = dbview::db::mysql::MySQLConnector::new(parsed_conn);
            connector.connect().await?;
            connector.extract_schema().await?
        }
    };

    println!("✓ Connected successfully!");
    println!();

    // Display schema summary
    println!("═══════════════════════════════════════════════════════════════");
    println!("Database: {}", database.name);
    println!("Tables: {}", database.tables.len());
    println!("Relations: {}", database.relations.len());
    println!("═══════════════════════════════════════════════════════════════");
    println!();

    for table in &database.tables {
        println!("📁 Table: {}", table.name);
        println!("   Columns: {}", table.columns.len());
        println!("   Primary Keys: {:?}", table.primary_keys);
        println!("   Foreign Keys: {}", table.foreign_keys.len());
        println!("   Indexes: {}", table.indexes.len());
        if let Some(count) = table.row_count {
            println!("   Row Count: {}", count);
        }

        // Show columns
        for col in &table.columns {
            let pk = if table.is_primary_key(&col.name) {
                " [PK]"
            } else {
                ""
            };
            let null = if col.nullable { "NULL" } else { "NOT NULL" };
            println!("      • {} - {} {}{}", col.name, col.data_type, null, pk);
        }

        // Show foreign keys
        if !table.foreign_keys.is_empty() {
            println!("   Foreign Keys:");
            for fk in &table.foreign_keys {
                println!(
                    "      → {} → {}.{}",
                    fk.column, fk.referenced_table, fk.referenced_column
                );
            }
        }

        println!();
    }

    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                   Test PASSED ✅                             ║");
    println!("╚══════════════════════════════════════════════════════════════╝");

    Ok(())
}
