pub mod mermaid;
pub mod markdown;
pub mod sql;

pub use mermaid::export_mermaid;
pub use markdown::export_markdown;
pub use sql::export_sql;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportFormat {
    Mermaid,
    Markdown,
    SQL,
    JSON,
}

impl std::fmt::Display for ExportFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportFormat::Mermaid => write!(f, "Mermaid ER Diagram"),
            ExportFormat::Markdown => write!(f, "Markdown Table"),
            ExportFormat::SQL => write!(f, "SQL DDL"),
            ExportFormat::JSON => write!(f, "JSON Schema"),
        }
    }
}

