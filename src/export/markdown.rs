use crate::models::Database;

/// Export database schema as Markdown tables
#[allow(dead_code)]
pub fn export_markdown(database: &Database) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("# Database Schema: {}\n\n", database.name));
    
    // Summary table
    output.push_str("## Summary\n\n");
    output.push_str("| Table | Columns | Primary Key | Foreign Keys | Indexes | Rows |\n");
    output.push_str("|-------|---------|-------------|--------------|---------|------|\n");
    
    for table in &database.tables {
        let pk = table.primary_keys.join(", ");
        let pk_display = if pk.is_empty() { "-" } else { &pk };
        let fk_count = table.foreign_keys.len();
        let idx_count = table.indexes.len();
        let row_count = table.row_count.map(|c| c.to_string()).unwrap_or_else(|| "?".to_string());
        
        output.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            table.name,
            table.columns.len(),
            pk_display,
            fk_count,
            idx_count,
            row_count
        ));
    }
    
    output.push_str("\n---\n\n");
    
    // Detailed table schemas
    output.push_str("## Table Details\n\n");
    
    for table in &database.tables {
        output.push_str(&format!("### `{}`\n\n", table.name));
        
        if let Some(count) = table.row_count {
            output.push_str(&format!("**Row count**: {}\n\n", count));
        }
        
        // Columns
        output.push_str("#### Columns\n\n");
        output.push_str("| Column | Type | Nullable | Default | Constraints |\n");
        output.push_str("|--------|------|----------|---------|-------------|\n");
        
        for col in &table.columns {
            let nullable = if col.nullable { "YES" } else { "NO" };
            let default_val = col.default_value.as_deref().unwrap_or("-");
            
            let mut constraints = Vec::new();
            if table.is_primary_key(&col.name) {
                constraints.push("PRIMARY KEY");
            }
            if col.auto_increment {
                constraints.push("AUTO_INCREMENT");
            }
            let constraints_str = if constraints.is_empty() {
                "-".to_string()
            } else {
                constraints.join(", ")
            };
            
            output.push_str(&format!(
                "| `{}` | {} | {} | {} | {} |\n",
                col.name,
                col.data_type,
                nullable,
                default_val,
                constraints_str
            ));
        }
        
        // Foreign keys
        if !table.foreign_keys.is_empty() {
            output.push_str("\n#### Foreign Keys\n\n");
            output.push_str("| Column | References | On Delete | On Update |\n");
            output.push_str("|--------|------------|-----------|-------|\n");
            
            for fk in &table.foreign_keys {
                let on_delete = fk.on_delete.as_ref()
                    .map(|a| format!("{:?}", a))
                    .unwrap_or_else(|| "-".to_string());
                let on_update = fk.on_update.as_ref()
                    .map(|a| format!("{:?}", a))
                    .unwrap_or_else(|| "-".to_string());
                
                output.push_str(&format!(
                    "| `{}` | `{}`.`{}` | {} | {} |\n",
                    fk.column,
                    fk.referenced_table,
                    fk.referenced_column,
                    on_delete,
                    on_update
                ));
            }
        }
        
        // Indexes
        if !table.indexes.is_empty() {
            output.push_str("\n#### Indexes\n\n");
            output.push_str("| Name | Columns | Unique | Type |\n");
            output.push_str("|------|---------|--------|------|\n");
            
            for idx in &table.indexes {
                let cols = idx.columns.join(", ");
                let unique = if idx.unique { "YES" } else { "NO" };
                
                output.push_str(&format!(
                    "| `{}` | {} | {} | {:?} |\n",
                    idx.name,
                    cols,
                    unique,
                    idx.index_type
                ));
            }
        }
        
        output.push_str("\n---\n\n");
    }
    
    // Relationships diagram (text)
    if !database.relations.is_empty() {
        output.push_str("## Relationships\n\n");
        
        for rel in &database.relations {
            output.push_str(&format!(
                "- `{}`.`{}` → `{}`.`{}` ({})\n",
                rel.from_table,
                rel.from_column,
                rel.to_table,
                rel.to_column,
                match rel.relation_type {
                    crate::models::schema::RelationType::OneToOne => "1:1",
                    crate::models::schema::RelationType::OneToMany => "1:N",
                    crate::models::schema::RelationType::ManyToOne => "N:1",
                    crate::models::schema::RelationType::ManyToMany => "N:M",
                }
            ));
        }
    }
    
    output
}

