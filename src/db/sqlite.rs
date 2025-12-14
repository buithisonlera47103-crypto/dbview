use crate::db::connector::{DatabaseConnector, DatabaseType};
use crate::models::schema::{IndexType, RelationType};
use crate::models::*;
use anyhow::{Context, Result};
use async_trait::async_trait;
use rusqlite::{Connection, OpenFlags};

pub struct SQLiteConnector {
    path: String,
}

impl SQLiteConnector {
    pub fn new(path: String) -> Self {
        Self { path }
    }

    fn open_connection(&self) -> Result<Connection> {
        Connection::open_with_flags(
            &self.path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .with_context(|| format!("Failed to open SQLite database: {}", self.path))
    }

    fn parse_column_type(type_str: &str) -> ColumnType {
        let type_upper = type_str.to_uppercase();

        if type_upper.contains("INT") {
            if type_upper.contains("BIG") {
                ColumnType::BigInt
            } else if type_upper.contains("SMALL") || type_upper.contains("TINY") {
                ColumnType::SmallInt
            } else {
                ColumnType::Integer
            }
        } else if type_upper.contains("CHAR")
            || type_upper.contains("CLOB")
            || type_upper.contains("TEXT")
        {
            if type_upper.starts_with("VARCHAR") {
                // Extract length from VARCHAR(n)
                let length = type_str
                    .split('(')
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok());
                ColumnType::Varchar { length }
            } else if type_upper.starts_with("CHAR") {
                let length = type_str
                    .split('(')
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);
                ColumnType::Char { length }
            } else {
                ColumnType::Text
            }
        } else if type_upper.contains("BLOB") {
            ColumnType::Blob
        } else if type_upper.contains("REAL")
            || type_upper.contains("FLOA")
            || type_upper.contains("DOUB")
        {
            if type_upper.contains("DOUB") {
                ColumnType::Double
            } else {
                ColumnType::Real
            }
        } else if type_upper.contains("DECIMAL") || type_upper.contains("NUMERIC") {
            ColumnType::Decimal {
                precision: 10,
                scale: 2,
            }
        } else if type_upper.contains("BOOL") {
            ColumnType::Boolean
        } else if type_upper.contains("DATE") {
            if type_upper.contains("TIME") {
                ColumnType::DateTime
            } else {
                ColumnType::Date
            }
        } else if type_upper.contains("TIME") {
            ColumnType::Time
        } else if type_upper.is_empty() {
            // SQLite allows columns without type
            ColumnType::Text
        } else {
            ColumnType::Unknown(type_str.to_string())
        }
    }
}

#[async_trait]
impl DatabaseConnector for SQLiteConnector {
    async fn connect(&mut self) -> Result<()> {
        // Test that we can open the database
        let _conn = self.open_connection()?;
        Ok(())
    }

    async fn extract_schema(&mut self) -> Result<Database> {
        let conn = self.open_connection()?;

        // Extract database name from path
        let db_name = std::path::Path::new(&self.path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        let mut database = Database::new(db_name);

        // Get all tables
        let mut stmt = conn.prepare(
            "SELECT name, sql FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;

        let table_names: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<std::result::Result<Vec<String>, _>>()?;

        // For each table, get its schema
        for table_name in table_names {
            let mut table = Table::new(table_name.clone());

            // Get columns using PRAGMA table_info
            let mut pragma_stmt = conn.prepare(&format!("PRAGMA table_info({})", table_name))?;

            let columns: Vec<(i32, String, String, bool, Option<String>, bool)> = pragma_stmt
                .query_map([], |row| {
                    Ok((
                        row.get(0)?,                // cid
                        row.get(1)?,                // name
                        row.get(2)?,                // type
                        row.get::<_, i32>(3)? != 0, // notnull
                        row.get(4)?,                // dflt_value
                        row.get::<_, i32>(5)? != 0, // pk
                    ))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;

            for (_cid, col_name, col_type, not_null, default_val, is_pk) in columns {
                let mut column = Column::new(col_name.clone(), Self::parse_column_type(&col_type));
                column.nullable = !not_null;
                column.default_value = default_val;

                if is_pk {
                    table.primary_keys.push(col_name.clone());
                }

                table.add_column(column);
            }

            // Get foreign keys using PRAGMA foreign_key_list
            let mut fk_stmt = conn.prepare(&format!("PRAGMA foreign_key_list({})", table_name))?;

            let foreign_keys: Vec<(String, String, String)> = fk_stmt
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(3)?, // from (column)
                        row.get::<_, String>(2)?, // table (referenced table)
                        row.get::<_, String>(4)?, // to (referenced column)
                    ))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;

            for (from_col, ref_table, ref_col) in foreign_keys {
                table.foreign_keys.push(ForeignKey {
                    column: from_col.clone(),
                    referenced_table: ref_table.clone(),
                    referenced_column: ref_col.clone(),
                    on_delete: None,
                    on_update: None,
                });

                // Also add to database relations
                database.relations.push(TableRelation {
                    from_table: table_name.clone(),
                    from_column: from_col,
                    to_table: ref_table,
                    to_column: ref_col,
                    relation_type: RelationType::ManyToOne,
                });
            }

            // Get indexes using PRAGMA index_list
            let mut idx_list_stmt = conn.prepare(&format!("PRAGMA index_list({})", table_name))?;

            let index_names: Vec<(String, bool)> = idx_list_stmt
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(1)?,   // name
                        row.get::<_, i32>(2)? != 0, // unique
                    ))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;

            for (idx_name, is_unique) in index_names {
                // Get index columns
                let mut idx_info_stmt =
                    conn.prepare(&format!("PRAGMA index_info({})", idx_name))?;

                let idx_columns: Vec<String> = idx_info_stmt
                    .query_map([], |row| row.get::<_, Option<String>>(2))?
                    .filter_map(|r| r.ok().flatten())
                    .collect();

                if !idx_columns.is_empty() {
                    table.indexes.push(Index {
                        name: idx_name,
                        columns: idx_columns,
                        unique: is_unique,
                        index_type: IndexType::BTree, // SQLite primarily uses B-Tree
                    });
                }
            }

            // Try to get row count (optional, might fail on large tables)
            if let Ok(mut count_stmt) =
                conn.prepare(&format!("SELECT COUNT(*) FROM {}", table_name))
            {
                if let Ok(count) = count_stmt.query_row([], |row| row.get::<_, i64>(0)) {
                    table.row_count = Some(count as u64);
                }
            }

            database.add_table(table);
        }

        Ok(database)
    }

    fn database_type(&self) -> DatabaseType {
        DatabaseType::SQLite
    }

    async fn test_connection(&mut self) -> Result<bool> {
        match self.open_connection() {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    async fn close(&mut self) -> Result<()> {
        // Connection is closed automatically when dropped
        Ok(())
    }
}
