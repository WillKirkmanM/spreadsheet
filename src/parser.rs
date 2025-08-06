use crate::spreadsheet::Spreadsheet;

/// Converts a column name (like "A", "B", "AA") to a zero-based column index.
/// Returns None if the name is invalid.
pub fn col_name_to_index(name: &str) -> Option<usize> {
    if name.is_empty() || name.chars().any(|c| !c.is_ascii_alphabetic()) {
        return None;
    }
    let mut index = 0;
    for c in name.to_uppercase().chars() {
        index = index * 26 + (c as usize - 'A' as usize + 1);
    }
    Some(index - 1)
}

/// Converts a cell reference string (e.g., "A1") to (row, col) coordinates.
pub fn cell_ref_to_coords(reference: &str) -> Option<(usize, usize)> {
    let col_part_end = reference.find(|c: char| c.is_ascii_digit())?;
    let (col_part, row_part) = reference.split_at(col_part_end);
    
    let col = col_name_to_index(col_part)?;
    let row = row_part.parse::<usize>().ok()?.saturating_sub(1); // 1-based to 0-based

    Some((row, col))
}

pub fn parse_and_eval_formula(formula: &str, spreadsheet: &Spreadsheet) -> Result<f64, String> {
    // Find the operator
    if let Some(op_pos) = formula.find(['+', '-', '*', '/']) {
        let op = formula.chars().nth(op_pos).unwrap();
        let (left_str, right_str) = formula.split_at(op_pos);
        let right_str = &right_str[1..]; // Skip the operator char

        let left_val = eval_operand(left_str.trim(), spreadsheet)?;
        let right_val = eval_operand(right_str.trim(), spreadsheet)?;

        match op {
            '+' => Ok(left_val + right_val),
            '-' => Ok(left_val - right_val),
            '*' => Ok(left_val * right_val),
            '/' => {
                if right_val == 0.0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(left_val / right_val)
                }
            }
            _ => Err("Unsupported operator".to_string()),
        }
    } else {
        // If no operator, it might be a single cell reference or a number
        eval_operand(formula.trim(), spreadsheet)
    }
}

/// Evaluates a single operand, which can be a number or a cell reference.
fn eval_operand(operand: &str, spreadsheet: &Spreadsheet) -> Result<f64, String> {
    // Try to parse as a number first
    if let Ok(num) = operand.parse::<f64>() {
        return Ok(num);
    }

    // Otherwise, try to parse as a cell reference
    if let Some((row, col)) = cell_ref_to_coords(operand) {
        match spreadsheet.get_cell(row, col) {
            Some(cell) => {
                let display_val = cell.get_display_value(spreadsheet);
                display_val.parse::<f64>().map_err(|_| "Cell does not contain a number".to_string())
            }
            None => Err(format!("Cell {} out of bounds", operand)),
        }
    } else {
        Err(format!("Invalid operand: {}", operand))
    }
}
