use crate::models::Database;

/// Main application state
pub struct App {
    pub database: Option<Database>,
    pub selected_table_index: usize,
    pub should_quit: bool,
    pub view_mode: ViewMode,
    pub search_query: String,
    pub search_mode: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewMode {
    TableList,
    TableDetail,
    ErDiagram,
    Help,
}

impl App {
    pub fn new() -> Self {
        Self {
            database: None,
            selected_table_index: 0,
            should_quit: false,
            view_mode: ViewMode::TableList,
            search_query: String::new(),
            search_mode: false,
        }
    }

    pub fn get_visible_tables(&self) -> Vec<(usize, &crate::models::Table)> {
        if let Some(db) = &self.database {
            if self.search_query.is_empty() {
                db.tables.iter().enumerate().collect()
            } else {
                let query_lower = self.search_query.to_lowercase();
                db.tables
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.name.to_lowercase().contains(&query_lower))
                    .collect()
            }
        } else {
            Vec::new()
        }
    }

    pub fn enter_search_mode(&mut self) {
        self.search_mode = true;
        self.search_query.clear();
    }

    pub fn exit_search_mode(&mut self) {
        self.search_mode = false;
        self.search_query.clear();
    }

    pub fn search_add_char(&mut self, c: char) {
        self.search_query.push(c);
    }

    pub fn search_backspace(&mut self) {
        self.search_query.pop();
    }

    pub fn set_database(&mut self, database: Database) {
        self.database = Some(database);
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_table(&mut self) {
        if let Some(db) = &self.database {
            let table_count = db.tables.len();
            if table_count > 0 {
                self.selected_table_index = (self.selected_table_index + 1) % table_count;
            }
        }
    }

    pub fn previous_table(&mut self) {
        if let Some(db) = &self.database {
            let table_count = db.tables.len();
            if table_count > 0 {
                if self.selected_table_index == 0 {
                    self.selected_table_index = table_count - 1;
                } else {
                    self.selected_table_index -= 1;
                }
            }
        }
    }

    pub fn jump_to_first(&mut self) {
        self.selected_table_index = 0;
    }

    pub fn jump_to_last(&mut self) {
        if let Some(db) = &self.database {
            if !db.tables.is_empty() {
                self.selected_table_index = db.tables.len() - 1;
            }
        }
    }

    pub fn get_selected_table(&self) -> Option<&crate::models::Table> {
        self.database
            .as_ref()
            .and_then(|db| db.tables.get(self.selected_table_index))
    }

    pub fn toggle_view(&mut self) {
        self.view_mode = match self.view_mode {
            ViewMode::TableList => ViewMode::TableDetail,  // Tab: 进入详情视图（分屏）
            ViewMode::TableDetail => ViewMode::ErDiagram,  // Tab: 切换到ER图（分屏）
            ViewMode::ErDiagram => ViewMode::TableList,    // Tab: 回到单列表
            ViewMode::Help => ViewMode::TableList,         // Tab: 退出帮助
        };
    }
    
    #[allow(dead_code)]
    pub fn toggle_right_panel(&mut self) {
        // 只在分屏模式下切换右侧面板
        match self.view_mode {
            ViewMode::TableDetail => self.view_mode = ViewMode::ErDiagram,
            ViewMode::ErDiagram => self.view_mode = ViewMode::TableDetail,
            _ => {}
        }
    }

    pub fn show_help(&mut self) {
        self.view_mode = ViewMode::Help;
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

