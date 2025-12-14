use crate::models::Database;
use anyhow::Result;
use async_trait::async_trait;

/// Database types supported by dbview
#[derive(Debug, Clone, PartialEq)]
pub enum DatabaseType {
    SQLite,
    PostgreSQL,
    MySQL,
}

impl std::fmt::Display for DatabaseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DatabaseType::SQLite => write!(f, "SQLite"),
            DatabaseType::PostgreSQL => write!(f, "PostgreSQL"),
            DatabaseType::MySQL => write!(f, "MySQL"),
        }
    }
}

/// Trait for database connectors
/// Each database implementation (SQLite, PostgreSQL, MySQL) implements this trait
#[async_trait]
pub trait DatabaseConnector {
    /// Connect to the database and extract schema
    async fn connect(&mut self) -> Result<()>;

    /// Extract the complete database schema
    async fn extract_schema(&mut self) -> Result<Database>;

    /// Get the database type
    #[allow(dead_code)]
    fn database_type(&self) -> DatabaseType;

    /// Test if the connection is alive
    #[allow(dead_code)]
    async fn test_connection(&mut self) -> Result<bool>;

    /// Close the connection
    #[allow(dead_code)]
    async fn close(&mut self) -> Result<()>;
}

/// Parse connection string and determine database type
pub fn parse_connection_string(conn_str: &str) -> Result<(DatabaseType, String)> {
    if conn_str.starts_with("postgres://") || conn_str.starts_with("postgresql://") {
        Ok((DatabaseType::PostgreSQL, conn_str.to_string()))
    } else if conn_str.starts_with("mysql://") {
        Ok((DatabaseType::MySQL, conn_str.to_string()))
    } else if conn_str.ends_with(".db")
        || conn_str.ends_with(".sqlite")
        || conn_str.ends_with(".sqlite3")
        || !conn_str.contains("://")
    {
        Ok((DatabaseType::SQLite, conn_str.to_string()))
    } else {
        anyhow::bail!(
            "Unable to determine database type from connection string: {}",
            conn_str
        )
    }
}
