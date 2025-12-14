use serde::{Deserialize, Serialize};

/// Represents a complete database schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Database {
    pub name: String,
    pub tables: Vec<Table>,
    pub relations: Vec<TableRelation>,
}

impl Database {
    pub fn new(name: String) -> Self {
        Self {
            name,
            tables: Vec::new(),
            relations: Vec::new(),
        }
    }

    pub fn add_table(&mut self, table: Table) {
        self.tables.push(table);
    }

    #[allow(dead_code)]
    pub fn get_table(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|t| t.name == name)
    }

    #[allow(dead_code)]
    pub fn find_relations(&self, table_name: &str) -> Vec<&TableRelation> {
        self.relations
            .iter()
            .filter(|r| r.from_table == table_name || r.to_table == table_name)
            .collect()
    }
}

/// Represents a database table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub primary_keys: Vec<String>,
    pub foreign_keys: Vec<ForeignKey>,
    pub indexes: Vec<Index>,
    pub row_count: Option<u64>,
}

impl Table {
    pub fn new(name: String) -> Self {
        Self {
            name,
            columns: Vec::new(),
            primary_keys: Vec::new(),
            foreign_keys: Vec::new(),
            indexes: Vec::new(),
            row_count: None,
        }
    }

    pub fn add_column(&mut self, column: Column) {
        self.columns.push(column);
    }

    #[allow(dead_code)]
    pub fn get_column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }

    pub fn is_primary_key(&self, column_name: &str) -> bool {
        self.primary_keys.contains(&column_name.to_string())
    }
}

/// Represents a table column
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    pub data_type: ColumnType,
    pub nullable: bool,
    pub default_value: Option<String>,
    pub auto_increment: bool,
    pub constraints: Vec<Constraint>,
}

impl Column {
    pub fn new(name: String, data_type: ColumnType) -> Self {
        Self {
            name,
            data_type,
            nullable: true,
            default_value: None,
            auto_increment: false,
            constraints: Vec::new(),
        }
    }
}

/// Column data types (simplified, will expand based on DB type)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ColumnType {
    Integer,
    BigInt,
    SmallInt,
    Real,
    Double,
    Decimal { precision: u8, scale: u8 },
    Varchar { length: Option<u32> },
    Text,
    Char { length: u32 },
    Boolean,
    Date,
    Time,
    DateTime,
    Timestamp,
    Json,
    Blob,
    Uuid,
    Unknown(String),
}

impl std::fmt::Display for ColumnType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ColumnType::Integer => write!(f, "INTEGER"),
            ColumnType::BigInt => write!(f, "BIGINT"),
            ColumnType::SmallInt => write!(f, "SMALLINT"),
            ColumnType::Real => write!(f, "REAL"),
            ColumnType::Double => write!(f, "DOUBLE"),
            ColumnType::Decimal { precision, scale } => {
                write!(f, "DECIMAL({},{})", precision, scale)
            }
            ColumnType::Varchar { length } => {
                if let Some(len) = length {
                    write!(f, "VARCHAR({})", len)
                } else {
                    write!(f, "VARCHAR")
                }
            }
            ColumnType::Text => write!(f, "TEXT"),
            ColumnType::Char { length } => write!(f, "CHAR({})", length),
            ColumnType::Boolean => write!(f, "BOOLEAN"),
            ColumnType::Date => write!(f, "DATE"),
            ColumnType::Time => write!(f, "TIME"),
            ColumnType::DateTime => write!(f, "DATETIME"),
            ColumnType::Timestamp => write!(f, "TIMESTAMP"),
            ColumnType::Json => write!(f, "JSON"),
            ColumnType::Blob => write!(f, "BLOB"),
            ColumnType::Uuid => write!(f, "UUID"),
            ColumnType::Unknown(s) => write!(f, "{}", s),
        }
    }
}

/// Column constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Constraint {
    NotNull,
    Unique,
    Check(String),
}

/// Foreign key relationship
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForeignKey {
    pub column: String,
    pub referenced_table: String,
    pub referenced_column: String,
    pub on_delete: Option<ReferentialAction>,
    pub on_update: Option<ReferentialAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReferentialAction {
    Cascade,
    SetNull,
    SetDefault,
    Restrict,
    NoAction,
}

/// Index information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Index {
    pub name: String,
    pub columns: Vec<String>,
    pub unique: bool,
    pub index_type: IndexType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IndexType {
    /// B-Tree index
    BTree,
    /// Hash index
    Hash,
    /// GiST index (PostgreSQL)
    GiST,
    /// GIN index (PostgreSQL)
    #[allow(clippy::upper_case_acronyms)]
    GIN,
    Other(String),
}

/// Represents a relationship between tables
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRelation {
    pub from_table: String,
    pub from_column: String,
    pub to_table: String,
    pub to_column: String,
    pub relation_type: RelationType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RelationType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}
