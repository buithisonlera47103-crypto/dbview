pub mod markdown;
pub mod mermaid;
pub mod sql;

#[allow(unused_imports)]
pub use markdown::export_markdown;
#[allow(unused_imports)]
pub use mermaid::export_mermaid;
#[allow(unused_imports)]
pub use sql::export_sql;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::upper_case_acronyms)]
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
