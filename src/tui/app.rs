use crate::models::Database;

/// Main application state
pub struct App {
    pub database: Option<Database>,
    pub selected_table_index: usize,
    pub should_quit: bool,
    pub view_mode: ViewMode,
    #[allow(dead_code)]
    pub search_query: String,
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
        }
    }

    pub fn set_database(&mut self, database: Database) {
        self.database = Some(database);
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_table(&mut self) {
        if let Some(db) = &self.database {
            if !db.tables.is_empty() {
                self.selected_table_index = (self.selected_table_index + 1) % db.tables.len();
            }
        }
    }

    pub fn previous_table(&mut self) {
        if let Some(db) = &self.database {
            if !db.tables.is_empty() {
                if self.selected_table_index == 0 {
                    self.selected_table_index = db.tables.len() - 1;
                } else {
                    self.selected_table_index -= 1;
                }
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
            ViewMode::TableList => ViewMode::TableDetail,
            ViewMode::TableDetail => ViewMode::ErDiagram,
            ViewMode::ErDiagram => ViewMode::TableList,
            ViewMode::Help => ViewMode::TableList,
        };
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

