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
            Constraint::Length(3), // Header
            Constraint::Min(0),    // Main content
            Constraint::Length(3), // Footer
        ])
        .split(f.area());

    render_header(f, chunks[0], app);

    // Use split panel layout for better UX
    match app.view_mode {
        ViewMode::TableList => render_table_list(f, chunks[1], app),
        ViewMode::TableDetail | ViewMode::ErDiagram => {
            // Split screen: list on left, detail/diagram on right
            let main_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(30), // Table list
                    Constraint::Percentage(70), // Detail/Diagram
                ])
                .split(chunks[1]);

            render_table_list(f, main_chunks[0], app);

            if app.view_mode == ViewMode::TableDetail {
                render_table_detail(f, main_chunks[1], app);
            } else {
                render_er_diagram(f, main_chunks[1], app);
            }
        }
        ViewMode::Help => render_help(f, chunks[1]),
    }

    render_footer(f, chunks[2], app);
}

fn render_header(f: &mut Frame, area: Rect, app: &App) {
    let title = if let Some(db) = &app.database {
        let visible_count = app.get_visible_tables().len();
        let total_count = db.tables.len();

        if app.search_mode || !app.search_query.is_empty() {
            format!(
                "DBView - {} ({}/{} tables)",
                db.name, visible_count, total_count
            )
        } else {
            format!("DBView - {} ({} tables)", db.name, total_count)
        }
    } else {
        "DBView - No database loaded".to_string()
    };

    let header = Paragraph::new(title)
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(header, area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let help_text = if app.search_mode {
        format!("Search: {} | ESC: Exit | Enter: Confirm", app.search_query)
    } else if !app.search_query.is_empty() {
        format!(
            "Filter: '{}' | /: New search | ESC: Clear",
            app.search_query
        )
    } else {
        match app.view_mode {
            ViewMode::Help => "q/ESC: Back to List".to_string(),
            ViewMode::TableList => {
                "Tab: View Details | /: Search | g/G: Jump | ?: Help | q: Quit".to_string()
            }
            ViewMode::TableDetail => "Tab: ER Diagram | Enter: Back to List | q: Quit".to_string(),
            ViewMode::ErDiagram => "Tab: Back to List | Enter: Details | q: Quit".to_string(),
        }
    };

    let style = if app.search_mode {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let footer = Paragraph::new(help_text)
        .style(style)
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

    let visible_indices = app.get_visible_tables();

    if visible_indices.is_empty() && !app.search_query.is_empty() {
        let msg = Paragraph::new(format!("No tables match '{}'", app.search_query))
            .style(Style::default().fg(Color::Yellow))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).title("Tables"));
        f.render_widget(msg, area);
        return;
    }

    let items: Vec<ListItem> = visible_indices
        .iter()
        .enumerate()
        .map(|(vis_idx, table_idx)| {
            let table = &db.tables[*table_idx];
            let style = if vis_idx == app.selected_visible_index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let content = if !app.search_query.is_empty() {
                // Highlight matching part
                let query_lower = app.search_query.to_lowercase();
                let name_lower = table.name.to_lowercase();

                if let Some(pos) = name_lower.find(&query_lower) {
                    let before = &table.name[..pos];
                    let matched = &table.name[pos..pos + app.search_query.len()];
                    let after = &table.name[pos + app.search_query.len()..];

                    vec![
                        Span::raw(before),
                        Span::styled(
                            matched,
                            Style::default()
                                .fg(Color::Green)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(format!("{} ({} columns)", after, table.columns.len())),
                    ]
                } else {
                    vec![Span::raw(format!(
                        "{} ({} columns)",
                        table.name,
                        table.columns.len()
                    ))]
                }
            } else {
                vec![Span::raw(format!(
                    "{} ({} columns)",
                    table.name,
                    table.columns.len()
                ))]
            };

            ListItem::new(Line::from(content)).style(style)
        })
        .collect();

    let title = if !app.search_query.is_empty() {
        format!("Tables - Filter: '{}'", app.search_query)
    } else {
        match app.view_mode {
            ViewMode::TableList => "Tables (Tab: View Details | /: Search)".to_string(),
            _ => "Tables (Select with j/k)".to_string(),
        }
    };

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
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
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Table Details"),
            );
        f.render_widget(msg, area);
        return;
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Table: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(&table.name),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Columns:",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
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
        lines.push(Line::from(vec![Span::styled(
            "Foreign Keys:",
            Style::default().add_modifier(Modifier::BOLD),
        )]));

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
        Line::from(vec![Span::styled(
            "DBView Help",
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Cyan),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Navigation:",
            Style::default().fg(Color::Yellow),
        )]),
        Line::from("  j / ↓        - Move down"),
        Line::from("  k / ↑        - Move up"),
        Line::from("  g            - Jump to first table"),
        Line::from("  G            - Jump to last table"),
        Line::from("  PgUp/PgDn    - Page up/down (10 tables)"),
        Line::from("  Tab / Space  - Switch view mode"),
        Line::from("  Enter        - View table details"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Search & Filter:",
            Style::default().fg(Color::Yellow),
        )]),
        Line::from("  /            - Enter search mode"),
        Line::from("  (typing)     - Filter tables by name"),
        Line::from("  ESC          - Exit search / Clear filter"),
        Line::from("  Enter        - Confirm search"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Commands:",
            Style::default().fg(Color::Yellow),
        )]),
        Line::from("  ?            - Show this help"),
        Line::from("  q / ESC      - Quit / Back"),
        Line::from("  Ctrl+C       - Force quit"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "View Modes:",
            Style::default().fg(Color::Yellow),
        )]),
        Line::from("  1. Table List     - Browse all tables"),
        Line::from("  2. Split View     - List + Detail (side-by-side)"),
        Line::from("  3. ER Diagram     - Visualize relationships"),
        Line::from(""),
        Line::from(vec![Span::styled(
            "Supported Databases:",
            Style::default().fg(Color::Green),
        )]),
        Line::from("  • SQLite      - ./database.db"),
        Line::from("  • PostgreSQL  - postgres://user:pass@host/db"),
        Line::from("  • MySQL       - mysql://user:pass@host/db"),
    ];

    let paragraph = Paragraph::new(help_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Help - Press q to close"),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(paragraph, area);
}
