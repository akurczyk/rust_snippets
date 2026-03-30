/// ## 8. Error handling
/// 
/// **CSV parser**
/// Write a function `parse_row(line: &str) -> Result<(String, u32, f64), String>` that parses a line of the form `"Alice,30,9.5"` into (name, age, score).
/// - Define a custom error enum `ParseError` with variants for missing fields, invalid integer, and invalid float.
/// - Implement `std::fmt::Display` for it.
/// - Use `?` to propagate errors inside the function (implement `From` conversions as needed).
/// - In `main`, process a slice of test lines with both valid and invalid data, collecting successes into a `Vec` and printing errors for failures.
/// 
/// **Target features:** custom error type, `impl Display`, `impl From`, `Result`, `?` operator, `match`, `unwrap_or_else`.

use std::fmt;

enum ParseError {
    MissingField(&'static str),
    InvalidInteger(String),
    InvalidFloat(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::MissingField(field) => write!(f, "Missing field: {}", field),
            ParseError::InvalidInteger(s) => write!(f, "Invalid integer: {}", s),
            ParseError::InvalidFloat(s) => write!(f, "Invalid float: {}", s),
        }
    }
}

impl fmt::Debug for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl From<ParseError> for String {
    fn from(err: ParseError) -> String {
        err.to_string()
    }
}

fn parse_row(line: &str) -> Result<(String, u32, f64), String> {
    let parts: Vec<&str> = line.split(',').collect();
    
    if parts.len() < 3 {
        Err(ParseError::MissingField("expected 3 fields").into())
    } else {
        let name = parts[0].to_string();
        let age = parts[1]
            .parse::<u32>()
            .map_err(|_| ParseError::InvalidInteger(parts[1].to_string()))?;
        let score = parts[2]
            .parse::<f64>()
            .map_err(|_| ParseError::InvalidFloat(parts[2].to_string()))?;
        
        Ok((name, age, score))
    }
}

fn main() {
    let test_lines = vec![
        "Alice,30,9.5",
        "Bob,25,8.3",
        "Charlie,invalid,7.2",
        "Diana,28",
        "Eve,35,10.0",
        "Frank,32,notafloat",
    ];
    
    for line in &test_lines {
        match parse_row(line) {
            Ok(result) => {
                println!("Parsed: {:?}", result);
            }
            Err(e) => println!("Error: {}", e),
        }
    }
}
