// Analyze demo database for index and dependency issues
use dbview::{analyzer::*, db::connector::DatabaseConnector};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║         DBView Database Analysis Demo                        ║");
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

    // Index Analysis
    println!("═══════════════════════════════════════════════════════════════");
    println!("1. Index Analysis");
    println!("═══════════════════════════════════════════════════════════════");

    let index_analysis = analyze_indexes(&database);

    if !index_analysis.missing_fk_indexes.is_empty() {
        println!("\n⚠️  Missing Indexes on Foreign Keys:");
        for missing in &index_analysis.missing_fk_indexes {
            println!(
                "  • {}.{} - {}",
                missing.table_name, missing.column_name, missing.reason
            );
        }
    } else {
        println!("\n✓ All foreign keys have indexes");
    }

    if !index_analysis.duplicate_indexes.is_empty() {
        println!("\n⚠️  Duplicate Indexes:");
        for dup in &index_analysis.duplicate_indexes {
            println!(
                "  • Table {}: '{}' and '{}' on columns {:?}",
                dup.table_name, dup.index1, dup.index2, dup.columns
            );
        }
    } else {
        println!("✓ No duplicate indexes found");
    }

    // Dependency Analysis
    println!("\n═══════════════════════════════════════════════════════════════");
    println!("2. Dependency Analysis");
    println!("═══════════════════════════════════════════════════════════════\n");

    let dep_analysis = analyze_dependencies(&database);

    if !dep_analysis.circular_dependencies.is_empty() {
        println!("⚠️  Circular Dependencies Detected:");
        for circ in &dep_analysis.circular_dependencies {
            println!("  • Cycle: {}", circ.tables.join(" → "));
        }
        println!();
    } else {
        println!("✓ No circular dependencies\n");
    }

    println!("Dependency Tree (deletion order):");
    for level in &dep_analysis.dependency_tree {
        println!("  Level {}: {}", level.level, level.tables.join(", "));
    }

    println!("\n═══════════════════════════════════════════════════════════════");
    println!("3. Recommendations");
    println!("═══════════════════════════════════════════════════════════════\n");

    let total_issues = index_analysis.missing_fk_indexes.len()
        + index_analysis.duplicate_indexes.len()
        + dep_analysis.circular_dependencies.len();

    if total_issues == 0 {
        println!("🎉 No issues found! Your database schema is well-designed.");
    } else {
        println!("Found {} potential issue(s):", total_issues);

        if !index_analysis.missing_fk_indexes.is_empty() {
            println!("\n  Recommendation: Add indexes to foreign key columns for better JOIN performance");
        }

        if !index_analysis.duplicate_indexes.is_empty() {
            println!("\n  Recommendation: Remove duplicate indexes to save space and improve write performance");
        }

        if !dep_analysis.circular_dependencies.is_empty() {
            println!("\n  Recommendation: Review circular dependencies - they may complicate data deletion");
        }
    }

    println!("\n╔══════════════════════════════════════════════════════════════╗");
    println!("║              Analysis Complete! 🔍                           ║");
    println!("╚══════════════════════════════════════════════════════════════╝");

    Ok(())
}
