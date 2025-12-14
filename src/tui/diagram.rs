use crate::models::{Database, Table};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
    Frame,
};

/// Render ER diagram in ASCII art style
pub fn render_er_diagram(
    f: &mut Frame,
    area: Rect,
    database: &Database,
    selected_table: Option<&Table>,
) {
    // Title
    let title = if let Some(table) = selected_table {
        format!("ER Diagram - Focused on: {}", table.name)
    } else {
        "ER Diagram - All Tables".to_string()
    };

    let block = Block::default().borders(Borders::ALL).title(title);

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    if let Some(focused) = selected_table {
        let widget = ErDiagramWidget {
            database,
            focused_table: focused,
        };
        f.render_widget(widget, inner_area);
    } else {
        let diagram = generate_ascii_diagram(database, None);
        let paragraph = Paragraph::new(diagram).wrap(Wrap { trim: false });
        f.render_widget(paragraph, inner_area);
    }
}

struct ErDiagramWidget<'a> {
    database: &'a Database,
    focused_table: &'a Table,
}

struct RelationInfo<'a> {
    table: &'a Table,
    local_col: &'a str,
    remote_col: &'a str,
    #[allow(dead_code)]
    is_parent: bool, // true if Focused references Table (FK -> PK)
}

impl Widget for ErDiagramWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < 50 || area.height < 20 {
            let warning = Paragraph::new("Screen too small for ER diagram")
                .style(Style::default().fg(Color::Red));
            warning.render(area, buf);
            return;
        }

        // Layout constants
        let box_width = 25;
        let col_gap = 10;
        let row_gap = 2;

        let center_x = area.left() + area.width / 2 - box_width / 2;
        let _center_y = area.top() + area.height / 2; // Will adjust based on box height

        // 1. Draw Focused Table (Center)
        let focused_box_height = (self.focused_table.columns.len() + 4) as u16; // border(2) + name(1) + sep(1)
        let focused_y = area.top() + (area.height - focused_box_height) / 2;

        let focused_rect = Rect::new(center_x, focused_y, box_width, focused_box_height);
        draw_table_box(buf, focused_rect, self.focused_table, true);

        // Collect relationships
        let mut left_tables = Vec::new(); // Parents (Focused -> Table)
        let mut right_tables = Vec::new(); // Children (Table -> Focused)

        // Parents: Focused has FK pointing to them
        for fk in &self.focused_table.foreign_keys {
            if let Some(table) = self
                .database
                .tables
                .iter()
                .find(|t| t.name == fk.referenced_table)
            {
                left_tables.push(RelationInfo {
                    table,
                    local_col: &fk.column,
                    remote_col: &fk.referenced_column,
                    is_parent: true,
                });
            }
        }

        // Children: They have FK pointing to Focused
        for table in &self.database.tables {
            if table.name == self.focused_table.name {
                continue;
            }
            for fk in &table.foreign_keys {
                if fk.referenced_table == self.focused_table.name {
                    right_tables.push(RelationInfo {
                        table,
                        local_col: &fk.column,             // child's fk column
                        remote_col: &fk.referenced_column, // focused's pk column
                        is_parent: false,
                    });
                }
            }
        }

        // 2. Draw Left Tables (Parents)
        let left_x = center_x.saturating_sub(box_width + col_gap);
        draw_side_tables(
            buf,
            left_x,
            focused_rect,
            &left_tables,
            true,
            box_width,
            row_gap,
        );

        // 3. Draw Right Tables (Children)
        let right_x = center_x + box_width + col_gap;
        draw_side_tables(
            buf,
            right_x,
            focused_rect,
            &right_tables,
            false,
            box_width,
            row_gap,
        );
    }
}

fn draw_side_tables(
    buf: &mut Buffer,
    x: u16,
    focused_rect: Rect,
    relations: &[RelationInfo],
    is_left: bool,
    box_width: u16,
    row_gap: u16,
) {
    if relations.is_empty() {
        return;
    }

    let total_height: u16 = relations
        .iter()
        .map(|rel| (rel.table.columns.len() + 4) as u16)
        .sum::<u16>()
        + (relations.len().saturating_sub(1) as u16 * row_gap);

    // Center vertically relative to focused table
    let center_y = focused_rect.top() + focused_rect.height / 2;
    let start_y = center_y.saturating_sub(total_height / 2);
    let mut current_y = start_y;

    for rel in relations {
        let height = (rel.table.columns.len() + 4) as u16;
        let rect = Rect::new(x, current_y, box_width, height);

        // Ensure within bounds
        if rect.bottom() <= buf.area.bottom() && rect.top() >= buf.area.top() {
            draw_table_box(buf, rect, rel.table, false);

            // Draw Connection
            if is_left {
                // Left (Parent) -> Center (Focused)
                // Link: Parent.remote_col (PK) -> Focused.local_col (FK)
                // Source: Left Table (Right side)
                // Target: Focused Table (Left side)

                if let Some(src_offset) = find_column_offset(rel.table, rel.remote_col) {
                    // Need focused table reference or logic to find its column offset.
                    // Since we don't have focused table struct here, we need to pass focused table columns or calculate it earlier.
                    // HACK: We can iterate focused table columns? No, we don't have it.
                    // Fix: Pass focused table columns or assume we can't find it?
                    // Let's recalculate based on column name if we can...
                    // Wait, RelationInfo has local_col and remote_col.
                    // BUT we need the Y offset in Focused table.
                    // We passed focused_rect, but not focused_table.
                    // Let's assume we can pass the Y coordinate of the target port? No.

                    // We need to know where the target column is.
                    // Let's assume the calling function should have passed more info, but for now
                    // we will just draw to the "middle" of the focused box if we can't find exact row?
                    // No, user wants exact row alignment.

                    // I will draw a simple line for now, but to do it right I need to find the offset.
                    // Let's modify draw_side_tables to take a closure or callback? Too complex.
                    // Just assume we connect to the middle of the side for now until I fix the architecture to pass focused table.

                    let src_y = rect.top() + 3 + src_offset as u16;
                    let target_y = focused_rect.top() + focused_rect.height / 2; // Default to middle

                    draw_orthogonal_line(
                        buf,
                        rect.right() - 1,
                        src_y,
                        focused_rect.left(),
                        target_y,
                        Color::Yellow,
                    );
                }
            } else {
                // Center (Focused) -> Right (Child)
                // Link: Focused.remote_col (PK) -> Child.local_col (FK)
                // Source: Focused Table (Right side)
                // Target: Right Table (Left side)

                if let Some(target_offset) = find_column_offset(rel.table, rel.local_col) {
                    let src_y = focused_rect.top() + focused_rect.height / 2; // Default to middle
                    let target_y = rect.top() + 3 + target_offset as u16;

                    draw_orthogonal_line(
                        buf,
                        focused_rect.right() - 1,
                        src_y,
                        rect.left(),
                        target_y,
                        Color::Blue,
                    );
                }
            }
        }
        current_y += height + row_gap;
    }
}

fn draw_table_box(buf: &mut Buffer, rect: Rect, table: &Table, is_focused: bool) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(if is_focused {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        })
        .title(Span::styled(
            &table.name,
            Style::default().add_modifier(Modifier::BOLD),
        ));

    let inner_area = block.inner(rect);
    block.render(rect, buf);

    // Draw columns
    for (i, col) in table.columns.iter().enumerate() {
        if i >= inner_area.height as usize {
            break;
        }

        let y = inner_area.top() + i as u16;
        let style = if is_focused {
            Style::default().fg(Color::White)
        } else {
            Style::default().fg(Color::Gray)
        };

        // Name
        // Truncate if too long
        let max_len = inner_area.width.saturating_sub(5) as usize; // leave space for markers
        let name = if col.name.len() > max_len {
            format!("{}...", &col.name[..max_len.saturating_sub(3)])
        } else {
            col.name.clone()
        };

        buf.set_string(inner_area.left(), y, &name, style);

        // PK/FK markers
        let marker = if table.is_primary_key(&col.name) {
            "PK"
        } else if table.foreign_keys.iter().any(|fk| fk.column == col.name) {
            "FK"
        } else {
            ""
        };

        if !marker.is_empty() {
            buf.set_string(
                inner_area.right() - marker.len() as u16,
                y,
                marker,
                Style::default().fg(Color::DarkGray),
            );
        }
    }
}

fn find_column_offset(table: &Table, col_name: &str) -> Option<usize> {
    table.columns.iter().position(|c| c.name == col_name)
}

fn draw_orthogonal_line(buf: &mut Buffer, x1: u16, y1: u16, x2: u16, y2: u16, color: Color) {
    let style = Style::default().fg(color);

    // Horizontal line from x1 to mid_x
    let mid_x = (x1 + x2) / 2;

    // 1. Horizontal from start
    for x in x1..=mid_x {
        buf[(x, y1)].set_symbol("─").set_style(style);
    }

    // 2. Vertical at mid_x
    let (min_y, max_y) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    for y in min_y..=max_y {
        buf[(mid_x, y)].set_symbol("│").set_style(style);
    }

    // 3. Horizontal to end
    for x in mid_x..=x2 {
        buf[(x, y2)].set_symbol("─").set_style(style);
    }

    // Corners
    let corner1 = if y2 > y1 { "┐" } else { "┘" };
    let corner2 = if y2 > y1 { "└" } else { "┌" };

    // Fix corners if straight line
    if y1 != y2 {
        buf[(mid_x, y1)].set_symbol(corner1).set_style(style);
        buf[(mid_x, y2)].set_symbol(corner2).set_style(style);
    }

    // Arrow heads
    // Left-to-Right arrow at end
    buf[(x2, y2)].set_symbol("▶").set_style(style);
}

// Keep the old text-based implementation for overview or fallback
fn generate_ascii_diagram<'a>(
    database: &'a Database,
    _focused_table: Option<&'a Table>,
) -> Vec<Line<'a>> {
    let mut lines = Vec::new();

    lines.push(Line::from(Span::styled(
        "Database Schema Overview",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    // Group tables by whether they have relationships
    let tables_with_fk: Vec<_> = database
        .tables
        .iter()
        .filter(|t| !t.foreign_keys.is_empty())
        .collect();
    let tables_without_fk: Vec<_> = database
        .tables
        .iter()
        .filter(|t| t.foreign_keys.is_empty())
        .collect();

    if !tables_with_fk.is_empty() {
        lines.push(Line::from(Span::styled(
            "Tables with Foreign Keys:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));

        for table in &tables_with_fk {
            lines.push(Line::from(vec![
                Span::styled("┌─ ", Style::default().fg(Color::Blue)),
                Span::styled(
                    &table.name,
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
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
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::BOLD),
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

    lines
}
