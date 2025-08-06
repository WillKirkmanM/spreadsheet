use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{error::Error, io};

mod app;
mod cell;
mod parser;
mod spreadsheet;
mod ui;

use crate::app::{App, InputMode};
use crate::ui::ui;

fn main() -> Result<(), Box<dyn Error>> {
    // --- Setup terminal ---
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // --- Create app and run it ---
    let mut app = App::new(30, 10); // 30 rows, 10 columns
    let res = run_app(&mut terminal, &mut app);

    // --- Restore terminal ---
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {:?}", err);
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    // Load the content of the selected cell into the input box initially
    app.update_input_from_cell();

    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            match app.input_mode {
                InputMode::Normal => match key.code {
                    KeyCode::Char('e') => {
                        app.input_mode = InputMode::Editing;
                    }
                    KeyCode::Char('q') => {
                        app.should_quit = true;
                    }
                    KeyCode::Left => {
                        app.cursor_col = app.cursor_col.saturating_sub(1);
                        app.update_input_from_cell();
                    }
                    KeyCode::Right => {
                        if app.cursor_col < app.spreadsheet.cols() - 1 {
                            app.cursor_col += 1;
                            app.update_input_from_cell();
                        }
                    }
                    KeyCode::Up => {
                        app.cursor_row = app.cursor_row.saturating_sub(1);
                        app.update_input_from_cell();
                    }
                    KeyCode::Down => {
                        if app.cursor_row < app.spreadsheet.rows() - 1 {
                            app.cursor_row += 1;
                            app.update_input_from_cell();
                        }
                    }
                    _ => {}
                },
                InputMode::Editing => match key.code {
                    KeyCode::Enter => {
                        app.spreadsheet.set_cell_from_str(
                            app.cursor_row,
                            app.cursor_col,
                            app.input.drain(..).collect(),
                        );
                        app.update_input_from_cell();
                    }
                    KeyCode::Char(c) => {
                        app.enter_char(c);
                    }
                    KeyCode::Backspace => {
                        app.delete_char();
                    }
                    KeyCode::Left => {
                        app.move_cursor_left();
                    }
                    KeyCode::Right => {
                        app.move_cursor_right();
                    }
                    KeyCode::Esc => {
                        app.input_mode = InputMode::Normal;
                    }
                    _ => {}
                },
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
