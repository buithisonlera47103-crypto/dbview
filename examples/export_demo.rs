// Export demo database in various formats
use dbview::{db::connector::DatabaseConnector, export::*};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║           DBView Export Functionality Demo                   ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();

    // Load demo database
    let mut connector = dbview::db::sqlite::SQLiteConnector::new("demo.db".to_string());
    connector.connect().await?;
    let database = connector.extract_schema().await?;

    println!(
        "✓ Loaded database: {} ({} tables)\n",
        database.name,
        database.tables.len()
    );

    // Export to different formats
    println!("═══════════════════════════════════════════════════════════════");
    println!("1. Mermaid ER Diagram");
    println!("═══════════════════════════════════════════════════════════════");
    let mermaid = export_mermaid(&database);
    println!("{}\n", mermaid);

    println!("═══════════════════════════════════════════════════════════════");
    println!("2. Markdown Documentation");
    println!("═══════════════════════════════════════════════════════════════");
    let markdown = export_markdown(&database);
    println!("{}\n", &markdown[..markdown.len().min(500)]); // Show first 500 chars
    println!("... (truncated, see full output below)\n");

    println!("═══════════════════════════════════════════════════════════════");
    println!("3. SQL DDL");
    println!("═══════════════════════════════════════════════════════════════");
    let sql = export_sql(&database);
    println!("{}\n", &sql[..sql.len().min(800)]); // Show first 800 chars
    println!("... (truncated)\n");

    // Save to files
    println!("═══════════════════════════════════════════════════════════════");
    println!("Saving exports to files...");
    println!("═══════════════════════════════════════════════════════════════");

    std::fs::write("schema.mermaid.md", mermaid)?;
    println!("✓ Saved: schema.mermaid.md");

    std::fs::write("schema.md", markdown)?;
    println!("✓ Saved: schema.md");

    std::fs::write("schema.sql", sql)?;
    println!("✓ Saved: schema.sql");

    let json = serde_json::to_string_pretty(&database)?;
    std::fs::write("schema.json", json)?;
    println!("✓ Saved: schema.json");

    println!();
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║              Export Demo Complete! 🎉                        ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    println!("Generated files:");
    println!("  • schema.mermaid.md - For GitHub/GitLab README");
    println!("  • schema.md - Complete documentation");
    println!("  • schema.sql - Recreate schema");
    println!("  • schema.json - Machine-readable format");
    println!();

    Ok(())
}
