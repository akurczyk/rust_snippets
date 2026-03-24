// Chapter 3.3 - Functions, parameters, return values, expressions vs statements
// rustc 01_functions.rs && ./01_functions

// Basic function with parameters (type annotations required)
fn add(x: i32, y: i32) -> i32 {
    x + y  // expression (no semicolon) = return value
}

// Multiple return via tuple
fn min_max(v: &[i32]) -> (i32, i32) {
    let mut lo = v[0];
    let mut hi = v[0];
    for &n in v {
        if n < lo { lo = n; }
        if n > hi { hi = n; }
    }
    (lo, hi)
}

// No return value (unit type ())
fn greet(name: &str) {
    println!("Hello, {name}!");
}

// Early return with explicit `return`
fn first_positive(nums: &[i32]) -> Option<i32> {
    for &n in nums {
        if n > 0 {
            return Some(n);
        }
    }
    None
}

// Nested function (inner function, private to outer scope)
fn outer(x: i32) -> i32 {
    fn double(n: i32) -> i32 {
        n * 2
    }
    double(x) + 1
}

// if as an expression in return position
fn abs_val(x: i32) -> i32 {
    if x < 0 { -x } else { x }
}

fn main() {
    println!("add(3,4) = {}", add(3, 4));
    greet("Rust");

    let nums = [3, -1, 7, 2, -5];
    let (lo, hi) = min_max(&nums);
    println!("min={lo}, max={hi}");

    match first_positive(&[-2, -1, 4, 5]) {
        Some(n) => println!("first positive: {n}"),
        None    => println!("no positive numbers"),
    }

    println!("outer(5)  = {}", outer(5));
    println!("abs_val(-9) = {}", abs_val(-9));

    // --- Statements vs expressions ---
    let y = {
        let x = 3;
        x * x + 1  // expression; no semicolon → value of block
    };
    println!("block expression y={y}");
}
