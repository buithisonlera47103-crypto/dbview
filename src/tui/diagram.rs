use crate::models::{Database, Table};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use std::collections::HashMap;

/// Render ER diagram in ASCII art style
pub fn render_er_diagram(f: &mut Frame, area: Rect, database: &Database, selected_table: Option<&Table>) {
    let diagram = generate_ascii_diagram(database, selected_table);
    
    let title = if let Some(table) = selected_table {
        format!("ER Diagram - Focused on: {}", table.name)
    } else {
        "ER Diagram - All Tables".to_string()
    };

    let paragraph = Paragraph::new(diagram)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title),
        )
        .wrap(Wrap { trim: false });

    f.render_widget(paragraph, area);
}

fn generate_ascii_diagram<'a>(database: &'a Database, focused_table: Option<&'a Table>) -> Vec<Line<'a>> {
    let mut lines = Vec::new();

    if database.tables.is_empty() {
        lines.push(Line::from(Span::styled(
            "No tables found in database",
            Style::default().fg(Color::Yellow),
        )));
        return lines;
    }

    // If we have a focused table, show it and its relations
    if let Some(focused) = focused_table {
        lines.extend(render_table_with_relations(database, focused));
    } else {
        // Show overview of all tables
        lines.extend(render_all_tables_overview(database));
    }

    lines
}

fn render_table_with_relations<'a>(database: &'a Database, focused: &'a Table) -> Vec<Line<'a>> {
    let mut lines = Vec::new();

    // Find related tables
    let mut related_tables = HashMap::new();
    
    for fk in &focused.foreign_keys {
        related_tables.insert(fk.referenced_table.clone(), "REFERENCES".to_string());
    }

    // Find tables that reference this one
    for table in &database.tables {
        if table.name == focused.name {
            continue;
        }
        for fk in &table.foreign_keys {
            if fk.referenced_table == focused.name {
                related_tables.insert(table.name.clone(), "REFERENCED BY".to_string());
            }
        }
    }

    // Title
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Table Relationship Diagram".to_string(),
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    // Draw focused table - create owned strings
    let table_box = create_table_box_text(&focused.name, &focused.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), true);
    lines.push(Line::from(table_box));
    lines.push(Line::from(""));

    // Draw relationships
    if !related_tables.is_empty() {
        for (rel_table_name, rel_type) in &related_tables {
            if let Some(rel_table) = database.tables.iter().find(|t| &t.name == rel_table_name) {
                // Draw relationship line
                let arrow = if rel_type == "REFERENCES" {
                    "    ↓ FOREIGN KEY".to_string()
                } else {
                    "    ↑ IS REFERENCED BY".to_string()
                };
                
                lines.push(Line::from(Span::styled(
                    arrow,
                    Style::default().fg(Color::Yellow),
                )));
                lines.push(Line::from(""));

                // Draw related table
                let cols: Vec<&str> = rel_table.columns.iter().map(|c| c.name.as_str()).collect();
                let rel_box = create_table_box_text(&rel_table.name, &cols, false);
                lines.push(Line::from(rel_box));
                lines.push(Line::from(""));
            }
        }
    } else {
        lines.push(Line::from(Span::styled(
            "  (No foreign key relationships)".to_string(),
            Style::default().fg(Color::DarkGray),
        )));
    }

    lines
}

fn render_all_tables_overview<'a>(database: &'a Database) -> Vec<Line<'a>> {
    let mut lines = Vec::new();

    lines.push(Line::from(Span::styled(
        "Database Schema Overview",
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    // Group tables by whether they have relationships
    let tables_with_fk: Vec<_> = database.tables.iter()
        .filter(|t| !t.foreign_keys.is_empty())
        .collect();
    let tables_without_fk: Vec<_> = database.tables.iter()
        .filter(|t| t.foreign_keys.is_empty())
        .collect();

    if !tables_with_fk.is_empty() {
        lines.push(Line::from(Span::styled(
            "Tables with Foreign Keys:",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));

        for table in &tables_with_fk {
            lines.push(Line::from(vec![
                Span::styled("┌─ ", Style::default().fg(Color::Blue)),
                Span::styled(&table.name, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::raw(format!(" ({} columns)", table.columns.len())),
            ]));

            for fk in &table.foreign_keys {
                lines.push(Line::from(vec![
                    Span::raw("│  "),
                    Span::styled("→ ", Style::default().fg(Color::Green)),
                    Span::raw(format!("{}.{}", fk.referenced_table, fk.referenced_column)),
                ]));
            }
            lines.push(Line::from(""));
        }
    }

    if !tables_without_fk.is_empty() {
        lines.push(Line::from(Span::styled(
            "Independent Tables:",
            Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));

        for table in tables_without_fk {
            lines.push(Line::from(vec![
                Span::styled("• ", Style::default().fg(Color::DarkGray)),
                Span::styled(&table.name, Style::default().fg(Color::White)),
                Span::raw(format!(" ({} columns)", table.columns.len())),
            ]));
        }
        lines.push(Line::from(""));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "💡 Press Enter to view detailed relationships for selected table",
        Style::default().fg(Color::Cyan),
    )));

    lines
}

/// Create a text representation of a table box (returns owned String to avoid lifetime issues)
fn create_table_box_text(name: &str, columns: &[&str], is_focused: bool) -> String {
    let mut result = String::new();
    
    // Limit width to prevent wrapping - max 20 chars for readability
    let max_col_width = columns.iter().map(|c| c.len()).max().unwrap_or(0).min(20);
    let box_width = name.len().max(max_col_width).min(20);
    let border_char = if is_focused { "=" } else { "-" };

    // Top border
    result.push_str(&format!("+{}+\n", border_char.repeat(box_width + 2)));

    // Table name (centered, truncate if too long)
    let display_name = if name.len() > box_width {
        format!("{}...", &name[..box_width - 3])
    } else {
        name.to_string()
    };
    result.push_str(&format!("| {:^width$} |\n", display_name, width = box_width));

    // Separator
    result.push_str(&format!("+{}+\n", border_char.repeat(box_width + 2)));

    // Columns (show first 3 to keep compact)
    let display_cols = if columns.len() > 3 {
        &columns[..3]
    } else {
        columns
    };

    for col in display_cols {
        let display_col = if col.len() > box_width {
            format!("{}...", &col[..box_width - 3])
        } else {
            col.to_string()
        };
        result.push_str(&format!("| {:<width$} |\n", display_col, width = box_width));
    }

    if columns.len() > 3 {
        result.push_str(&format!("| {:<width$} |\n", format!("+{} more", columns.len() - 3), width = box_width));
    }

    // Bottom border
    result.push_str(&format!("+{}+", border_char.repeat(box_width + 2)));

    result
}

