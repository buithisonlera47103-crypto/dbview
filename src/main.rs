mod db;
mod models;
mod tui;
mod export;
mod analyzer;

use anyhow::Result;
use clap::Parser;
use db::connector::DatabaseConnector;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "dbview")]
#[command(author = "DBView Contributors")]
#[command(version = "0.1.0")]
#[command(about = "Beautiful database schema visualization in your terminal", long_about = None)]
struct Args {
    /// Database connection string or file path
    /// Examples:
    ///   - SQLite: ./database.db
    ///   - PostgreSQL: postgres://user:pass@localhost/dbname
    ///   - MySQL: mysql://user:pass@localhost/dbname
    #[arg(value_name = "DATABASE")]
    database: String,

    /// Tick rate in milliseconds
    #[arg(short, long, default_value = "250")]
    tick_rate: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Parse connection string
    let (db_type, conn_str) = db::connector::parse_connection_string(&args.database)?;
    
    println!("Connecting to {} database...", db_type);

    // Create appropriate connector based on database type
    let database = match db_type {
        db::DatabaseType::SQLite => {
            let mut connector = db::sqlite::SQLiteConnector::new(conn_str);
            connector.connect().await?;
            connector.extract_schema().await?
        }
        db::DatabaseType::PostgreSQL => {
            let mut connector = db::postgres::PostgresConnector::new(conn_str);
            connector.connect().await?;
            connector.extract_schema().await?
        }
        db::DatabaseType::MySQL => {
            let mut connector = db::mysql::MySQLConnector::new(conn_str);
            connector.connect().await?;
            connector.extract_schema().await?
        }
    };

    println!("Successfully loaded schema: {} tables found", database.tables.len());

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run
    let mut app = tui::App::new();
    app.set_database(database);
    
    let tick_rate = Duration::from_millis(args.tick_rate);
    let res = run_app(&mut terminal, app, tick_rate).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    mut app: tui::App,
    tick_rate: Duration,
) -> Result<()> {
    let event_handler = tui::EventHandler::new(tick_rate);

    loop {
        terminal.draw(|f| tui::ui::render(f, &app))?;

        match event_handler.next()? {
            tui::Event::Key(key) => {
                tui::event::handle_key_event(&mut app, key)?;
            }
            tui::Event::Tick => {
                // Handle periodic updates if needed
            }
            tui::Event::Resize(_, _) => {
                // Terminal resized, will redraw automatically
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
