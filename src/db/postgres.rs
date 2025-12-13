use crate::db::connector::{DatabaseConnector, DatabaseType};
use crate::models::*;
use crate::models::schema::{IndexType, ReferentialAction, RelationType};
use anyhow::{Context, Result};
use async_trait::async_trait;
use tokio_postgres::{Client, NoTls};

pub struct PostgresConnector {
    connection_string: String,
    client: Option<Client>,
}

impl PostgresConnector {
    pub fn new(connection_string: String) -> Self {
        Self {
            connection_string,
            client: None,
        }
    }

    fn parse_column_type(pg_type: &str) -> ColumnType {
        let type_lower = pg_type.to_lowercase();
        
        match type_lower.as_str() {
            // Integer types
            "smallint" | "int2" | "smallserial" | "serial2" => ColumnType::SmallInt,
            "integer" | "int" | "int4" | "serial" | "serial4" => ColumnType::Integer,
            "bigint" | "int8" | "bigserial" | "serial8" => ColumnType::BigInt,
            
            // Floating point
            "real" | "float4" => ColumnType::Real,
            "double precision" | "float8" => ColumnType::Double,
            
            // Character types
            t if t.starts_with("character varying") || t.starts_with("varchar") => {
                // Try to extract length
                let length = type_lower
                    .split('(')
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok());
                ColumnType::Varchar { length }
            }
            t if t.starts_with("character") || t.starts_with("char") => {
                let length = type_lower
                    .split('(')
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);
                ColumnType::Char { length }
            }
            "text" => ColumnType::Text,
            
            // Numeric
            t if t.starts_with("numeric") || t.starts_with("decimal") => {
                ColumnType::Decimal { precision: 10, scale: 2 }
            }
            
            // Boolean
            "boolean" | "bool" => ColumnType::Boolean,
            
            // Date/Time
            "date" => ColumnType::Date,
            "time" | "time without time zone" => ColumnType::Time,
            "timestamp" | "timestamp without time zone" => ColumnType::DateTime,
            "timestamp with time zone" | "timestamptz" => ColumnType::Timestamp,
            
            // JSON
            "json" | "jsonb" => ColumnType::Json,
            
            // UUID
            "uuid" => ColumnType::Uuid,
            
            // Binary
            "bytea" => ColumnType::Blob,
            
            // Unknown
            _ => ColumnType::Unknown(pg_type.to_string()),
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
impl DatabaseConnector for PostgresConnector {
    async fn connect(&mut self) -> Result<()> {
        let (client, connection) = tokio_postgres::connect(&self.connection_string, NoTls)
            .await
            .with_context(|| format!("Failed to connect to PostgreSQL: {}", self.connection_string))?;

        // Spawn the connection to run in the background
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                eprintln!("PostgreSQL connection error: {}", e);
            }
        });

        self.client = Some(client);
        Ok(())
    }

    async fn extract_schema(&mut self) -> Result<Database> {
        let client = self.client.as_ref().context("Not connected to PostgreSQL")?;

        // Extract database name from connection string
        let db_name = self.connection_string
            .split('/')
            .last()
            .and_then(|s| s.split('?').next())
            .unwrap_or("postgres")
            .to_string();

        let mut database = Database::new(db_name);

        // Get all tables in public schema
        let table_rows = client
            .query(
                "SELECT table_name 
                 FROM information_schema.tables 
                 WHERE table_schema = 'public' 
                   AND table_type = 'BASE TABLE'
                 ORDER BY table_name",
                &[],
            )
            .await
            .context("Failed to query tables")?;

        for table_row in table_rows {
            let table_name: String = table_row.get(0);
            let mut table = Table::new(table_name.clone());

            // Get columns
            let column_rows = client
                .query(
                    "SELECT column_name, data_type, is_nullable, column_default, 
                            character_maximum_length, numeric_precision, numeric_scale
                     FROM information_schema.columns
                     WHERE table_schema = 'public' AND table_name = $1
                     ORDER BY ordinal_position",
                    &[&table_name],
                )
                .await?;

            for col_row in column_rows {
                let col_name: String = col_row.get(0);
                let data_type: String = col_row.get(1);
                let is_nullable: String = col_row.get(2);
                let default_value: Option<String> = col_row.get(3);

                let mut column = Column::new(
                    col_name.clone(),
                    Self::parse_column_type(&data_type),
                );
                column.nullable = is_nullable == "YES";
                column.default_value = default_value;

                table.add_column(column);
            }

            // Get primary keys
            let pk_rows = client
                .query(
                    "SELECT kcu.column_name
                     FROM information_schema.table_constraints tc
                     JOIN information_schema.key_column_usage kcu
                       ON tc.constraint_name = kcu.constraint_name
                       AND tc.table_schema = kcu.table_schema
                     WHERE tc.constraint_type = 'PRIMARY KEY'
                       AND tc.table_schema = 'public'
                       AND tc.table_name = $1",
                    &[&table_name],
                )
                .await?;

            for pk_row in pk_rows {
                let col_name: String = pk_row.get(0);
                table.primary_keys.push(col_name);
            }

            // Get foreign keys
            let fk_rows = client
                .query(
                    "SELECT
                        kcu.column_name,
                        ccu.table_name AS foreign_table_name,
                        ccu.column_name AS foreign_column_name,
                        rc.delete_rule,
                        rc.update_rule
                     FROM information_schema.table_constraints AS tc
                     JOIN information_schema.key_column_usage AS kcu
                       ON tc.constraint_name = kcu.constraint_name
                       AND tc.table_schema = kcu.table_schema
                     JOIN information_schema.constraint_column_usage AS ccu
                       ON ccu.constraint_name = tc.constraint_name
                       AND ccu.table_schema = tc.table_schema
                     JOIN information_schema.referential_constraints AS rc
                       ON tc.constraint_name = rc.constraint_name
                     WHERE tc.constraint_type = 'FOREIGN KEY'
                       AND tc.table_schema = 'public'
                       AND tc.table_name = $1",
                    &[&table_name],
                )
                .await?;

            for fk_row in fk_rows {
                let column: String = fk_row.get(0);
                let referenced_table: String = fk_row.get(1);
                let referenced_column: String = fk_row.get(2);
                let delete_rule: String = fk_row.get(3);
                let update_rule: String = fk_row.get(4);

                table.foreign_keys.push(ForeignKey {
                    column: column.clone(),
                    referenced_table: referenced_table.clone(),
                    referenced_column: referenced_column.clone(),
                    on_delete: Self::parse_referential_action(&delete_rule),
                    on_update: Self::parse_referential_action(&update_rule),
                });

                // Add to database relations
                database.relations.push(TableRelation {
                    from_table: table_name.clone(),
                    from_column: column,
                    to_table: referenced_table,
                    to_column: referenced_column,
                    relation_type: RelationType::ManyToOne,
                });
            }

            // Get indexes
            let index_rows = client
                .query(
                    "SELECT
                        i.relname AS index_name,
                        a.attname AS column_name,
                        ix.indisunique AS is_unique,
                        am.amname AS index_type
                     FROM pg_class t
                     JOIN pg_index ix ON t.oid = ix.indrelid
                     JOIN pg_class i ON i.oid = ix.indexrelid
                     JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = ANY(ix.indkey)
                     JOIN pg_am am ON i.relam = am.oid
                     WHERE t.relkind = 'r'
                       AND t.relname = $1
                       AND t.relnamespace = (SELECT oid FROM pg_namespace WHERE nspname = 'public')
                     ORDER BY i.relname, a.attnum",
                    &[&table_name],
                )
                .await?;

            // Group indexes by name
            let mut indexes_map: std::collections::HashMap<String, (Vec<String>, bool, String)> = 
                std::collections::HashMap::new();

            for idx_row in index_rows {
                let index_name: String = idx_row.get(0);
                let column_name: String = idx_row.get(1);
                let is_unique: bool = idx_row.get(2);
                let index_type: String = idx_row.get(3);

                indexes_map
                    .entry(index_name)
                    .or_insert((Vec::new(), is_unique, index_type))
                    .0
                    .push(column_name);
            }

            for (name, (columns, unique, idx_type)) in indexes_map {
                let index_type_enum = match idx_type.as_str() {
                    "btree" => IndexType::BTree,
                    "hash" => IndexType::Hash,
                    "gist" => IndexType::GiST,
                    "gin" => IndexType::GIN,
                    _ => IndexType::Other(idx_type),
                };

                table.indexes.push(Index {
                    name,
                    columns,
                    unique,
                    index_type: index_type_enum,
                });
            }

            // Get row count (optional, may be slow for large tables)
            if let Ok(count_row) = client
                .query_one(
                    &format!("SELECT COUNT(*) FROM \"{}\"", table_name),
                    &[],
                )
                .await
            {
                let count: i64 = count_row.get(0);
                table.row_count = Some(count as u64);
            }

            database.add_table(table);
        }

        Ok(database)
    }

    #[allow(dead_code)]
    fn database_type(&self) -> DatabaseType {
        DatabaseType::PostgreSQL
    }

    #[allow(dead_code)]
    async fn test_connection(&mut self) -> Result<bool> {
        if let Some(client) = &self.client {
            match client.query_one("SELECT 1", &[]).await {
                Ok(_) => Ok(true),
                Err(_) => Ok(false),
            }
        } else {
            Ok(false)
        }
    }

    #[allow(dead_code)]
    async fn close(&mut self) -> Result<()> {
        self.client = None;
        Ok(())
    }
}

