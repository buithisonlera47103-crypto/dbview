use crate::db::connector::{DatabaseConnector, DatabaseType};
use crate::models::*;
use crate::models::schema::{IndexType, ReferentialAction, RelationType};
use anyhow::{Context, Result};
use async_trait::async_trait;
use mysql_async::{prelude::*, Conn, OptsBuilder};

pub struct MySQLConnector {
    connection_string: String,
    conn: Option<Conn>,
}

impl MySQLConnector {
    pub fn new(connection_string: String) -> Self {
        Self {
            connection_string,
            conn: None,
        }
    }

    fn parse_column_type(mysql_type: &str) -> ColumnType {
        let type_lower = mysql_type.to_lowercase();
        
        match type_lower.as_str() {
            // Integer types
            t if t.contains("tinyint(1)") => ColumnType::Boolean,
            t if t.starts_with("tinyint") => ColumnType::SmallInt,
            t if t.starts_with("smallint") => ColumnType::SmallInt,
            t if t.starts_with("mediumint") || t.starts_with("int") => ColumnType::Integer,
            t if t.starts_with("bigint") => ColumnType::BigInt,
            
            // Floating point
            t if t.starts_with("float") => ColumnType::Real,
            t if t.starts_with("double") => ColumnType::Double,
            
            // Decimal
            t if t.starts_with("decimal") || t.starts_with("numeric") => {
                ColumnType::Decimal { precision: 10, scale: 2 }
            }
            
            // String types
            t if t.starts_with("varchar") => {
                let length = mysql_type
                    .split('(')
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok());
                ColumnType::Varchar { length }
            }
            t if t.starts_with("char") => {
                let length = mysql_type
                    .split('(')
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);
                ColumnType::Char { length }
            }
            t if t.starts_with("text") || t.starts_with("tinytext") 
                || t.starts_with("mediumtext") || t.starts_with("longtext") => {
                ColumnType::Text
            }
            
            // Binary
            t if t.starts_with("blob") || t.starts_with("binary") 
                || t.starts_with("varbinary") => {
                ColumnType::Blob
            }
            
            // Date/Time
            "date" => ColumnType::Date,
            "time" => ColumnType::Time,
            "datetime" => ColumnType::DateTime,
            "timestamp" => ColumnType::Timestamp,
            
            // JSON
            "json" => ColumnType::Json,
            
            // Unknown
            _ => ColumnType::Unknown(mysql_type.to_string()),
        }
    }

    fn parse_referential_action(action: &str) -> Option<ReferentialAction> {
        match action.to_uppercase().as_str() {
            "CASCADE" => Some(ReferentialAction::Cascade),
            "SET NULL" => Some(ReferentialAction::SetNull),
            "SET DEFAULT" => Some(ReferentialAction::SetDefault),
            "RESTRICT" => Some(ReferentialAction::Restrict),
            "NO ACTION" => Some(ReferentialAction::NoAction),
            _ => None,
        }
    }
}

#[async_trait]
impl DatabaseConnector for MySQLConnector {
    async fn connect(&mut self) -> Result<()> {
        let opts = OptsBuilder::from_opts(self.connection_string.as_str());
        let conn = Conn::new(opts)
            .await
            .with_context(|| format!("Failed to connect to MySQL: {}", self.connection_string))?;

        self.conn = Some(conn);
        Ok(())
    }

    async fn extract_schema(&mut self) -> Result<Database> {
        let conn = self.conn.as_mut().context("Not connected to MySQL")?;

        // Get database name from connection
        let db_name: String = conn
            .query_first("SELECT DATABASE()")
            .await?
            .context("No database selected")?;

        let mut database = Database::new(db_name.clone());

        // Get all tables
        let tables: Vec<String> = conn
            .query(format!(
                "SELECT table_name FROM information_schema.tables 
                 WHERE table_schema = '{}' AND table_type = 'BASE TABLE'
                 ORDER BY table_name",
                db_name
            ))
            .await?;

        for table_name in tables {
            let mut table = Table::new(table_name.clone());

            // Get columns
            let columns: Vec<(String, String, String, Option<String>, String)> = conn
                .query(format!(
                    "SELECT column_name, column_type, is_nullable, column_default, column_key
                     FROM information_schema.columns
                     WHERE table_schema = '{}' AND table_name = '{}'
                     ORDER BY ordinal_position",
                    db_name, table_name
                ))
                .await?;

            for (col_name, col_type, is_nullable, default_value, column_key) in columns {
                let mut column = Column::new(
                    col_name.clone(),
                    Self::parse_column_type(&col_type),
                );
                column.nullable = is_nullable == "YES";
                column.default_value = default_value;

                // Check if it's a primary key
                if column_key == "PRI" {
                    table.primary_keys.push(col_name.clone());
                }

                table.add_column(column);
            }

            // Get foreign keys
            let foreign_keys: Vec<(String, String, String, String, String)> = conn
                .query(format!(
                    "SELECT 
                        kcu.column_name,
                        kcu.referenced_table_name,
                        kcu.referenced_column_name,
                        rc.delete_rule,
                        rc.update_rule
                     FROM information_schema.key_column_usage kcu
                     JOIN information_schema.referential_constraints rc
                       ON kcu.constraint_name = rc.constraint_name
                       AND kcu.constraint_schema = rc.constraint_schema
                     WHERE kcu.table_schema = '{}'
                       AND kcu.table_name = '{}'
                       AND kcu.referenced_table_name IS NOT NULL",
                    db_name, table_name
                ))
                .await?;

            for (column, ref_table, ref_column, delete_rule, update_rule) in foreign_keys {
                table.foreign_keys.push(ForeignKey {
                    column: column.clone(),
                    referenced_table: ref_table.clone(),
                    referenced_column: ref_column.clone(),
                    on_delete: Self::parse_referential_action(&delete_rule),
                    on_update: Self::parse_referential_action(&update_rule),
                });

                // Add to database relations
                database.relations.push(TableRelation {
                    from_table: table_name.clone(),
                    from_column: column,
                    to_table: ref_table,
                    to_column: ref_column,
                    relation_type: RelationType::ManyToOne,
                });
            }

            // Get indexes
            let indexes: Vec<(String, String, bool)> = conn
                .query(format!(
                    "SELECT 
                        index_name,
                        column_name,
                        non_unique
                     FROM information_schema.statistics
                     WHERE table_schema = '{}'
                       AND table_name = '{}'
                     ORDER BY index_name, seq_in_index",
                    db_name, table_name
                ))
                .await?;

            // Group indexes by name
            let mut indexes_map: std::collections::HashMap<String, (Vec<String>, bool)> = 
                std::collections::HashMap::new();

            for (index_name, column_name, non_unique) in indexes {
                // Skip primary key index as it's already tracked
                if index_name == "PRIMARY" {
                    continue;
                }

                let is_unique = non_unique == false;
                indexes_map
                    .entry(index_name)
                    .or_insert((Vec::new(), is_unique))
                    .0
                    .push(column_name);
            }

            for (name, (columns, unique)) in indexes_map {
                table.indexes.push(Index {
                    name,
                    columns,
                    unique,
                    index_type: IndexType::BTree, // MySQL primarily uses BTree
                });
            }

            // Get row count
            if let Ok(Some(count)) = conn
                .query_first::<u64, _>(format!("SELECT COUNT(*) FROM `{}`", table_name))
                .await
            {
                table.row_count = Some(count);
            }

            database.add_table(table);
        }

        Ok(database)
    }

    #[allow(dead_code)]
    fn database_type(&self) -> DatabaseType {
        DatabaseType::MySQL
    }

    #[allow(dead_code)]
    async fn test_connection(&mut self) -> Result<bool> {
        if let Some(conn) = &mut self.conn {
            match conn.query_first::<u8, _>("SELECT 1").await {
                Ok(_) => Ok(true),
                Err(_) => Ok(false),
            }
        } else {
            Ok(false)
        }
    }

    #[allow(dead_code)]
    async fn close(&mut self) -> Result<()> {
        if let Some(mut conn) = self.conn.take() {
            let _ = conn.disconnect().await;
        }
        Ok(())
    }
}

