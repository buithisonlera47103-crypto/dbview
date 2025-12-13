use crate::tui::app::{App, ViewMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

/// Render the main UI
pub fn render(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(0),     // Main content
            Constraint::Length(3),  // Footer
        ])
        .split(f.area());

    render_header(f, chunks[0], app);
    
    match app.view_mode {
        ViewMode::TableList => render_table_list(f, chunks[1], app),
        ViewMode::TableDetail => render_table_detail(f, chunks[1], app),
        ViewMode::ErDiagram => render_er_diagram(f, chunks[1], app),
        ViewMode::Help => render_help(f, chunks[1]),
    }
    
    render_footer(f, chunks[2], app);
}

fn render_header(f: &mut Frame, area: Rect, app: &App) {
    let title = if let Some(db) = &app.database {
        format!("DBView - {} ({} tables)", db.name, db.tables.len())
    } else {
        "DBView - No database loaded".to_string()
    };

    let header = Paragraph::new(title)
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(header, area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let help_text = match app.view_mode {
        ViewMode::Help => "q/ESC: Back | ",
        _ => "q: Quit | ?: Help | j/k: Navigate | Tab: Switch View | Enter: Details",
    };

    let footer = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(footer, area);
}

fn render_table_list(f: &mut Frame, area: Rect, app: &App) {
    let Some(db) = &app.database else {
        let msg = Paragraph::new("No database loaded")
            .style(Style::default().fg(Color::Red))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title("Tables"));
        f.render_widget(msg, area);
        return;
    };

    let items: Vec<ListItem> = db
        .tables
        .iter()
        .enumerate()
        .map(|(i, table)| {
            let style = if i == app.selected_table_index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let content = format!(
                "{} ({} columns)",
                table.name,
                table.columns.len()
            );

            ListItem::new(content).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Tables (j/k to navigate)"),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(list, area);
}

fn render_table_detail(f: &mut Frame, area: Rect, app: &App) {
    let Some(table) = app.get_selected_table() else {
        let msg = Paragraph::new("No table selected")
            .style(Style::default().fg(Color::Red))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title("Table Details"));
        f.render_widget(msg, area);
        return;
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Table: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(&table.name),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Columns:", Style::default().add_modifier(Modifier::BOLD)),
        ]),
    ];

    for col in &table.columns {
        let pk_marker = if table.is_primary_key(&col.name) {
            " [PK]"
        } else {
            ""
        };
        
        let nullable = if col.nullable { "NULL" } else { "NOT NULL" };
        
        lines.push(Line::from(format!(
            "  • {} - {} {}{}",
            col.name, col.data_type, nullable, pk_marker
        )));
    }

    if !table.foreign_keys.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("Foreign Keys:", Style::default().add_modifier(Modifier::BOLD)),
        ]));
        
        for fk in &table.foreign_keys {
            lines.push(Line::from(format!(
                "  • {} → {}.{}",
                fk.column, fk.referenced_table, fk.referenced_column
            )));
        }
    }

    let paragraph = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Table Details - {}", table.name)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, area);
}

fn render_er_diagram(f: &mut Frame, area: Rect, app: &App) {
    if let Some(db) = &app.database {
        let selected_table = app.get_selected_table();
        crate::tui::diagram::render_er_diagram(f, area, db, selected_table);
    } else {
        let msg = Paragraph::new("No database loaded")
            .style(Style::default().fg(Color::Red))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title("ER Diagram"));
        f.render_widget(msg, area);
    }
}

fn render_help(f: &mut Frame, area: Rect) {
    let help_text = vec![
        Line::from(vec![
            Span::styled("DBView Help", Style::default().add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("Navigation:"),
        Line::from("  j / ↓      - Move down"),
        Line::from("  k / ↑      - Move up"),
        Line::from("  Tab        - Switch view mode"),
        Line::from("  Enter      - View table details"),
        Line::from(""),
        Line::from("Commands:"),
        Line::from("  ?          - Show this help"),
        Line::from("  q / ESC    - Quit / Back"),
        Line::from("  Ctrl+C     - Force quit"),
        Line::from(""),
        Line::from("View Modes:"),
        Line::from("  1. Table List    - Browse all tables"),
        Line::from("  2. Table Detail  - View columns and constraints"),
        Line::from("  3. ER Diagram    - Visualize relationships"),
    ];

    let paragraph = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title("Help"))
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, area);
}

