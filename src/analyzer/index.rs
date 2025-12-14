use crate::models::{Database, Table};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct IndexAnalysis {
    pub missing_fk_indexes: Vec<MissingIndex>,
    pub duplicate_indexes: Vec<DuplicateIndex>,
    pub unused_indexes: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct MissingIndex {
    pub table_name: String,
    pub column_name: String,
    pub reason: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DuplicateIndex {
    pub table_name: String,
    pub index1: String,
    pub index2: String,
    pub columns: Vec<String>,
}

/// Analyze database indexes and find potential issues
#[allow(dead_code)]
pub fn analyze_indexes(database: &Database) -> IndexAnalysis {
    let mut analysis = IndexAnalysis {
        missing_fk_indexes: Vec::new(),
        duplicate_indexes: Vec::new(),
        unused_indexes: Vec::new(),
    };

    for table in &database.tables {
        // Check for missing indexes on foreign key columns
        for fk in &table.foreign_keys {
            if !has_index_on_column(table, &fk.column) {
                analysis.missing_fk_indexes.push(MissingIndex {
                    table_name: table.name.clone(),
                    column_name: fk.column.clone(),
                    reason: format!(
                        "Foreign key to {}.{}",
                        fk.referenced_table, fk.referenced_column
                    ),
                });
            }
        }

        // Check for duplicate indexes
        for i in 0..table.indexes.len() {
            for j in (i + 1)..table.indexes.len() {
                let idx1 = &table.indexes[i];
                let idx2 = &table.indexes[j];

                // Check if columns are the same
                if idx1.columns == idx2.columns {
                    analysis.duplicate_indexes.push(DuplicateIndex {
                        table_name: table.name.clone(),
                        index1: idx1.name.clone(),
                        index2: idx2.name.clone(),
                        columns: idx1.columns.clone(),
                    });
                }
            }
        }
    }

    analysis
}

#[allow(dead_code)]
fn has_index_on_column(table: &Table, column: &str) -> bool {
    table.indexes.iter().any(|idx| {
        // Check if index starts with the column
        // Case 1: Single column index on this column
        // Case 2: Composite index starting with this column
        !idx.columns.is_empty() && idx.columns[0] == column
    })
}
