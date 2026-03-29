/// ## 1. Variables & types
/// 
/// **Temperature converter**
/// Write a program that converts a Celsius temperature to Fahrenheit and Kelvin.
/// - Store the Celsius value as `f64`.
/// - Use a constant for absolute zero offset (273.15).
/// - Shadow the original variable to produce a rounded integer version of the Fahrenheit result.
/// - Print all three values with `println!`.
/// 
/// **Target features:** `let`, `let mut`, `const`, shadowing, numeric types, type annotations.
/// 
/// ---
/// 
/// Celsius → Fahrenheit: (C * 9/5) + 32
/// Celsius → Kelvin: C + 273.15

use std::io;

const ABSOLUTE_ZERO_OFFSET: f64 = 273.15;

fn main() {
    println!("Temperature converter");
    println!();

    println!("Please provide temperature in °C: ");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error: Read error");
    let celsius: f64 = input.trim().parse().expect("Error: Provided value is not a number");
    println!();

    let fahrenheit: f64 = (celsius * 9.0 / 5.0) + 32.0;
    let kelvin: f64 = celsius + ABSOLUTE_ZERO_OFFSET;

    println!("Parsed and computed values:");
    println!("{:>8.2} °C", celsius);
    println!("{:>8.2} °F", fahrenheit);
    println!("{:>8.2} K", kelvin);
    println!();

    let kelvin: i32 = kelvin.round() as i32;

    println!("Rounded Kelvins:");
    println!("{:>8} K", kelvin);
}
