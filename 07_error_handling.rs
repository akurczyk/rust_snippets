// Chapter 9.2 - Error handling with Result, ?, unwrap, expect, panic
// rustc 07_error_handling.rs && ./07_error_handling

use std::fmt;
use std::num::ParseIntError;

// ----------------------------------------------------------------
// Custom error type
// ----------------------------------------------------------------
#[derive(Debug)]
enum AppError {
    Parse(ParseIntError),
    NegativeNumber(i32),
    DivisionByZero,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Parse(e)          => write!(f, "parse error: {e}"),
            AppError::NegativeNumber(n) => write!(f, "negative number: {n}"),
            AppError::DivisionByZero    => write!(f, "division by zero"),
        }
    }
}

// Implement From so ? can convert ParseIntError → AppError automatically
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

// ----------------------------------------------------------------
// Functions that return Result
// ----------------------------------------------------------------

// Basic Result return
fn parse_positive(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.parse()?;   // ? converts ParseIntError via From impl above
    if n < 0 {
        return Err(AppError::NegativeNumber(n));
    }
    Ok(n)
}

fn divide(a: i32, b: i32) -> Result<i32, AppError> {
    if b == 0 {
        Err(AppError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}

// Chain multiple ? operators
fn compute(s: &str, divisor: i32) -> Result<i32, AppError> {
    let n = parse_positive(s)?;  // propagates on error
    let result = divide(n, divisor)?;
    Ok(result * 2)
}

// ----------------------------------------------------------------
// Option handling
// ----------------------------------------------------------------

fn first_even(nums: &[i32]) -> Option<i32> {
    nums.iter().find(|&&x| x % 2 == 0).copied()
}

fn main() {
    // --- match on Result ---
    match parse_positive("42") {
        Ok(n)  => println!("parsed: {n}"),
        Err(e) => println!("error: {e}"),
    }

    match parse_positive("-5") {
        Ok(n)  => println!("parsed: {n}"),
        Err(e) => println!("error: {e}"),
    }

    match parse_positive("abc") {
        Ok(n)  => println!("parsed: {n}"),
        Err(e) => println!("error: {e}"),
    }

    // --- unwrap_or / unwrap_or_else ---
    let val = parse_positive("bad").unwrap_or(0);
    println!("unwrap_or default: {val}");

    let val2 = parse_positive("bad").unwrap_or_else(|e| {
        println!("recovering from: {e}");
        -1
    });
    println!("unwrap_or_else: {val2}");

    // --- expect (panics with a message on Err) ---
    let good: i32 = "100".parse().expect("should be a valid integer");
    println!("expect: {good}");

    // --- chained ? via compute ---
    for (s, d) in [("20", 4), ("0", 1), ("-3", 2), ("abc", 1), ("10", 0)] {
        match compute(s, d) {
            Ok(n)  => println!("compute({s},{d}) = {n}"),
            Err(e) => println!("compute({s},{d}) error: {e}"),
        }
    }

    // --- Option methods ---
    let nums = [1, 3, 5, 4, 7];
    match first_even(&nums) {
        Some(n) => println!("first even: {n}"),
        None    => println!("no even numbers"),
    }

    // map, and_then on Option
    let doubled = first_even(&nums).map(|n| n * 2);
    println!("doubled first even: {:?}", doubled);

    // --- if let / while let on Result ---
    let results: Vec<Result<i32, _>> = vec!["1", "two", "3"]
        .iter()
        .map(|s| s.parse::<i32>())
        .collect();

    for r in &results {
        if let Ok(n) = r {
            println!("if let Ok: {n}");
        }
    }

    // --- panic! (only for unrecoverable situations) ---
    // Uncomment to see it in action:
    // panic!("crash and burn");

    // --- is_ok / is_err predicates ---
    println!("is_ok:  {}", parse_positive("5").is_ok());
    println!("is_err: {}", parse_positive("-1").is_err());
}
