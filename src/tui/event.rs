use anyhow::Result;
use crossterm::event::{self, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

/// Events that can occur in the application
#[derive(Debug, Clone)]
pub enum Event {
    Key(KeyEvent),
    Tick,
    #[allow(dead_code)]
    Resize(u16, u16),
}

/// Handles terminal events
pub struct EventHandler {
    tick_rate: Duration,
}

impl EventHandler {
    pub fn new(tick_rate: Duration) -> Self {
        Self { tick_rate }
    }

    pub fn next(&self) -> Result<Event> {
        if event::poll(self.tick_rate)? {
            match event::read()? {
                event::Event::Key(key) => Ok(Event::Key(key)),
                event::Event::Resize(w, h) => Ok(Event::Resize(w, h)),
                _ => Ok(Event::Tick),
            }
        } else {
            Ok(Event::Tick)
        }
    }
}

/// Handle keyboard input for the application
pub fn handle_key_event(app: &mut crate::tui::App, key: KeyEvent) -> Result<()> {
    use crate::tui::app::ViewMode;

    match key.code {
        // Quit application
        KeyCode::Char('q') | KeyCode::Esc => {
            if app.view_mode == ViewMode::Help {
                app.view_mode = ViewMode::TableList;
            } else {
                app.quit();
            }
        }
        // Quit with Ctrl+C
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.quit();
        }
        // Show help
        KeyCode::Char('?') | KeyCode::F(1) => {
            app.show_help();
        }
        // Navigation (vim-like)
        KeyCode::Char('j') | KeyCode::Down => {
            app.next_table();
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.previous_table();
        }
        // Toggle view mode
        KeyCode::Tab | KeyCode::Char(' ') => {
            app.toggle_view();
        }
        KeyCode::Enter => {
            if app.view_mode == ViewMode::TableList {
                app.view_mode = ViewMode::TableDetail;
            }
        }
        _ => {}
    }

    Ok(())
}

