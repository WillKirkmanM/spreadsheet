use crate::spreadsheet::Spreadsheet;
use crate::parser::parse_and_eval_formula;
use std::fmt;

/// Represents the different types of content a cell can hold.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Empty,
    Number(f64),
    Text(String),
    Formula(String),
}

impl Cell {
    /// Returns the display value of the cell.
    /// If the cell contains a formula, it evaluates it.
    /// If the formula is invalid, it returns an error string.
    pub fn get_display_value(&self, spreadsheet: &Spreadsheet) -> String {
        match self {
            Cell::Empty => String::new(),
            Cell::Number(n) => n.to_string(),
            Cell::Text(t) => t.clone(),
            Cell::Formula(f) => {
                // The formula string starts with '=', we pass the rest to the parser.
                match parse_and_eval_formula(&f[1..], spreadsheet) {
                    Ok(result) => result.to_string(),
                    Err(e) => format!("#ERR: {}", e),
                }
            }
        }
    }

    /// Returns the raw content of the cell for editing.
    pub fn get_raw_content(&self) -> String {
        match self {
            Cell::Empty => String::new(),
            Cell::Number(n) => n.to_string(),
            Cell::Text(t) => t.clone(),
            Cell::Formula(f) => f.clone(),
        }
    }
}

/// Default implementation for a new cell.
impl Default for Cell {
    fn default() -> Self {
        Cell::Empty
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.get_raw_content())
    }
}
