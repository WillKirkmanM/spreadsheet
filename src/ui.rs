use crate::app::{App, InputMode};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Cell as TuiCell, Paragraph, Row, Table},
};

/// Renders the user interface.
pub fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // For the input box
            Constraint::Min(0),    // For the spreadsheet
        ])
        .split(f.size());

    // Create the input box
    let input_box = Paragraph::new(app.input.as_str())
        .style(match app.input_mode {
            InputMode::Normal => Style::default(),
            InputMode::Editing => Style::default().fg(Color::Yellow),
        })
        .block(Block::default().borders(Borders::ALL).title("Edit Cell (Press 'e' to edit, 'Esc' to stop)"));
    f.render_widget(input_box, chunks[0]);

    // Show cursor in input box only when editing
    if app.input_mode == InputMode::Editing {
        f.set_cursor(
            chunks[0].x + app.cursor_position as u16 + 1,
            chunks[0].y + 1,
        );
    }

    // Create the spreadsheet table
    let selected_style = Style::default().add_modifier(Modifier::REVERSED);
    let normal_style = Style::default().bg(Color::DarkGray);
    
    let header_cells = (0..app.spreadsheet.cols())
        .map(|i| {
            let col_name = std::char::from_u32('A' as u32 + i as u32).unwrap_or('?');
            TuiCell::from(col_name.to_string()).style(Style::default().fg(Color::Red))
        });
    let header = Row::new(header_cells)
        .style(normal_style)
        .height(1);

    let rows = (0..app.spreadsheet.rows()).map(|row_idx| {
        let cells = (0..app.spreadsheet.cols()).map(|col_idx| {
            let cell_content = app.spreadsheet
                .get_cell(row_idx, col_idx)
                .map(|c| c.get_display_value(&app.spreadsheet))
                .unwrap_or_default();
            
            let cell = TuiCell::from(cell_content);
            if row_idx == app.cursor_row && col_idx == app.cursor_col {
                cell.style(selected_style)
            } else {
                cell
            }
        });
        Row::new(cells).height(1)
    });

    // Calculate column widths dynamically
    let col_widths: Vec<Constraint> = (0..app.spreadsheet.cols())
        .map(|_| Constraint::Length(10)) // Fixed width for simplicity
        .collect();

    let table = Table::new(rows, &col_widths)
        .header(header)
        .block(Block::default().borders(Borders::ALL).title("Spreadsheet"))
        .widths(&[Constraint::Length(4)].into_iter().chain(col_widths.into_iter()).collect::<Vec<_>>());

    // We need to create a new layout for the table with row numbers
    let table_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(4), // For row numbers
            Constraint::Min(0),    // For the table itself
        ])
        .split(chunks[1]);

    // Create row numbers
    let row_numbers: Vec<Row> = (0..app.spreadsheet.rows())
        .map(|i| Row::new(vec![TuiCell::from(format!("{}", i + 1))]))
        .collect();
    
    let row_number_table = Table::new(row_numbers, [Constraint::Length(4)])
        .header(Row::new(vec![TuiCell::from(" ")]).style(normal_style).height(1))
        .block(Block::default().borders(Borders::LEFT | Borders::TOP | Borders::BOTTOM));

    f.render_widget(row_number_table, table_chunks[0]);
    f.render_widget(table, table_chunks[1]);
}
