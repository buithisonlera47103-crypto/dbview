use crate::models::Database;

/// Export database schema as Mermaid ER diagram
#[allow(dead_code)]
pub fn export_mermaid(database: &Database) -> String {
    let mut output = String::new();
    
    output.push_str("```mermaid\n");
    output.push_str("erDiagram\n");
    
    // Define entities (tables)
    for table in &database.tables {
        output.push_str(&format!("    {} {{\n", sanitize_name(&table.name)));
        
        for col in &table.columns {
            let pk_marker = if table.is_primary_key(&col.name) { " PK" } else { "" };
            let null_marker = if !col.nullable { " \"NOT NULL\"" } else { "" };
            
            output.push_str(&format!(
                "        {} {}{}{}\n",
                col.data_type,
                sanitize_name(&col.name),
                pk_marker,
                null_marker
            ));
        }
        
        output.push_str("    }\n");
    }
    
    output.push_str("\n");
    
    // Define relationships
    for relation in &database.relations {
        // Determine cardinality (simplified for now)
        let cardinality = match relation.relation_type {
            crate::models::schema::RelationType::OneToOne => "||--||",
            crate::models::schema::RelationType::OneToMany => "||--o{",
            crate::models::schema::RelationType::ManyToOne => "}o--||",
            crate::models::schema::RelationType::ManyToMany => "}o--o{",
        };
        
        output.push_str(&format!(
            "    {} {} {} : \"{}\"\n",
            sanitize_name(&relation.from_table),
            cardinality,
            sanitize_name(&relation.to_table),
            relation.from_column
        ));
    }
    
    output.push_str("```\n");
    
    output
}

/// Sanitize table/column names for Mermaid (remove special chars, spaces)
#[allow(dead_code)]
fn sanitize_name(name: &str) -> String {
    name.replace(' ', "_")
        .replace('-', "_")
        .replace('.', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_name() {
        assert_eq!(sanitize_name("user_table"), "user_table");
        assert_eq!(sanitize_name("user-table"), "user_table");
        assert_eq!(sanitize_name("user.table"), "user_table");
    }
}

