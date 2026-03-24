// Chapter 6.1, 6.2 - Enums, match, Option<T>, if let
// rustc 05_enums_match.rs && ./05_enums_match

// --- Simple enum ---
#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

// --- Enum with associated data ---
#[derive(Debug)]
enum Shape {
    Circle(f64),           // radius
    Rectangle(f64, f64),   // width, height
    Triangle { base: f64, height: f64 }, // named fields
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r)                    => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h)              => w * h,
            Shape::Triangle { base, height }    => 0.5 * base * height,
        }
    }
}

// --- Enum with IP address example (from the book) ---
#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

// --- Coin with match returning a value ---
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(String), // carries the state name
}

fn value_in_cents(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny             => { println!("Lucky penny!"); 1 }
        Coin::Nickel            => 5,
        Coin::Dime              => 10,
        Coin::Quarter(state)    => { println!("Quarter from {state}"); 25 }
    }
}

fn main() {
    // --- Simple enum ---
    let dir = Direction::North;
    println!("direction: {:?}", dir);

    match dir {
        Direction::North => println!("heading North"),
        Direction::South => println!("heading South"),
        d                => println!("heading {:?}", d), // catch-all with binding
    }

    // --- Enum with data ---
    let shapes = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
        Shape::Triangle { base: 3.0, height: 8.0 },
    ];
    for s in &shapes {
        println!("{:?} → area = {:.2}", s, s.area());
    }

    // --- IpAddr ---
    let home  = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    println!("{:?}  {:?}", home, loopback);

    // --- Coin ---
    let coins = vec![
        Coin::Penny,
        Coin::Quarter(String::from("Alaska")),
        Coin::Dime,
    ];
    let total: u32 = coins.iter().map(|c| value_in_cents(c)).sum();
    println!("total cents: {total}");

    // --- Option<T> ---
    let some_number: Option<i32> = Some(42);
    let no_number:   Option<i32> = None;

    // match on Option
    match some_number {
        Some(n) => println!("got {n}"),
        None    => println!("nothing"),
    }

    // unwrap_or provides a default
    println!("no_number or default: {}", no_number.unwrap_or(0));

    // --- if let: concise single-arm match ---
    if let Some(n) = some_number {
        println!("if let: n={n}");
    }

    // --- Nested match / catch-all with _ ---
    let roll = 7u8;
    match roll {
        3 => println!("three"),
        7 => println!("seven – lucky!"),
        _ => println!("other: {roll}"), // _ discards the value
    }
}
