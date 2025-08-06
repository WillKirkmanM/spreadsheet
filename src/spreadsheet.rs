use crate::cell::Cell;

/// Represents the entire spreadsheet grid.
#[derive(Clone)]
pub struct Spreadsheet {
    /// The grid of cells, stored as a vector of vectors.
    pub cells: Vec<Vec<Cell>>,
    // We could use a HashMap<(usize, usize), Cell> for sparse spreadsheets,
    // but Vec<Vec<Cell>> is simpler for this example.
}

impl Spreadsheet {
    /// Creates a new spreadsheet with the given dimensions.
    pub fn new(rows: usize, cols: usize) -> Self {
        Spreadsheet {
            cells: vec![vec![Cell::default(); cols]; rows],
        }
    }

    /// Returns the number of rows.
    pub fn rows(&self) -> usize {
        self.cells.len()
    }

    /// Returns the number of columns.
    pub fn cols(&self) -> usize {
        self.cells.get(0).map_or(0, |row| row.len())
    }

    /// Gets a reference to a cell at a given coordinate.
    /// Returns None if the coordinates are out of bounds.
    pub fn get_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.cells.get(row).and_then(|r| r.get(col))
    }

    /// Gets a mutable reference to a cell at a given coordinate.
    /// Returns None if the coordinates are out of bounds.
    pub fn get_cell_mut(&mut self, row: usize, col: usize) -> Option<&mut Cell> {
        self.cells.get_mut(row).and_then(|r| r.get_mut(col))
    }

    /// Updates a cell's content based on a string input.
    /// It determines if the input is a number, a formula, or text.
    pub fn set_cell_from_str(&mut self, row: usize, col: usize, input: String) {
        if let Some(cell) = self.get_cell_mut(row, col) {
            if input.is_empty() {
                *cell = Cell::Empty;
            } else if input.starts_with('=') {
                *cell = Cell::Formula(input);
            } else if let Ok(num) = input.parse::<f64>() {
                *cell = Cell::Number(num);
            } else {
                *cell = Cell::Text(input);
            }
        }
    }
}
