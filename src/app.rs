use crate::spreadsheet::Spreadsheet;

#[derive(PartialEq)]
pub enum InputMode {
    Normal, // Navigating the spreadsheet
    Editing, // Typing into a cell
}

pub struct App {
    pub spreadsheet: Spreadsheet,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub input: String,
    pub cursor_position: usize,
    pub input_mode: InputMode,
    pub should_quit: bool,
}

impl App {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            spreadsheet: Spreadsheet::new(rows, cols),
            cursor_row: 0,
            cursor_col: 0,
            input: String::new(),
            cursor_position: 0,
            input_mode: InputMode::Normal,
            should_quit: false,
        }
    }

    /// Moves the cursor within the input string.
    pub fn move_cursor_left(&mut self) {
        let cursor_moved = self.cursor_position.saturating_sub(1);
        self.cursor_position = self.clamp_cursor(cursor_moved);
    }

    pub fn move_cursor_right(&mut self) {
        let cursor_moved = self.cursor_position.saturating_add(1);
        self.cursor_position = self.clamp_cursor(cursor_moved);
    }

    /// Inserts a character at the current cursor position.
    pub fn enter_char(&mut self, new_char: char) {
        self.input.insert(self.cursor_position, new_char);
        self.move_cursor_right();
    }

    /// Deletes the character behind the cursor.
    pub fn delete_char(&mut self) {
        let is_not_at_start = self.cursor_position != 0;
        if is_not_at_start {
            let current_idx = self.cursor_position;
            let from_left_to_current_char = current_idx - 1;
            let before_char_to_delete = self.input.chars().take(from_left_to_current_char);
            let after_char_to_delete = self.input.chars().skip(current_idx);
            self.input = before_char_to_delete.chain(after_char_to_delete).collect();
            self.move_cursor_left();
        }
    }

    /// Clamps the cursor position to be within the input string's bounds.
    pub fn clamp_cursor(&self, new_cursor_pos: usize) -> usize {
        new_cursor_pos.clamp(0, self.input.len())
    }

    /// Resets the cursor to the end of the input string.
    pub fn reset_cursor(&mut self) {
        self.cursor_position = self.input.len();
    }
    
    /// Updates the input field with the content of the currently selected cell.
    pub fn update_input_from_cell(&mut self) {
        self.input = self.spreadsheet
            .get_cell(self.cursor_row, self.cursor_col)
            .map(|c| c.get_raw_content())
            .unwrap_or_default();
        self.reset_cursor();
    }
}
