// Macros: declarative (macro_rules!) and built-in macros
// rustc 01b_macros.rs && ./01b_macros
//
// Macros are expanded at compile time and operate on syntax trees,
// not values — that's why println! can accept a format string literal
// and a variadic number of arguments, which regular functions cannot.

// ----------------------------------------------------------------
// DECLARATIVE MACROS  (macro_rules!)
// ----------------------------------------------------------------

// Simple macro — like an inline function but works on syntax
macro_rules! square {
    ($x:expr) => { $x * $x };
}

// Variadic macro — accepts any number of arguments (like vec!)
macro_rules! sum_all {
    // base case: single element
    ($x:expr) => { $x };
    // recursive case: first + rest
    ($x:expr, $($rest:expr),+) => { $x + sum_all!($($rest),+) };
}

// Macro that generates a function
macro_rules! make_greeter {
    ($name:ident, $greeting:expr) => {
        fn $name(who: &str) {
            println!("{}, {who}!", $greeting);
        }
    };
}
make_greeter!(say_hi,    "Hi");
make_greeter!(say_howdy, "Howdy");

// Macro with multiple match arms (like match but on syntax patterns)
macro_rules! describe {
    (true)    => { println!("it's true!") };
    (false)   => { println!("it's false!") };
    ($x:expr) => { println!("it's something: {}", $x) };
}

fn main() {
    // ----------------------------------------------------------------
    // Declarative macros (macro_rules!)
    // ----------------------------------------------------------------
    println!("--- macro_rules! ---");

    println!("square!(5)        = {}", square!(5));
    println!("square!(2+3)      = {}", square!(2 + 3)); // expands to (2+3)*(2+3)

    println!("sum_all!(1,2,3,4) = {}", sum_all!(1, 2, 3, 4));

    say_hi("Alice");
    say_howdy("Bob");

    describe!(true);
    describe!(false);
    describe!(42);

    // ----------------------------------------------------------------
    // Built-in macros
    // ----------------------------------------------------------------
    println!("\n--- built-in macros ---");

    // println! / print! / eprintln! — formatted output
    println!("hello {}", "world");
    print!("no newline ");
    println!("← continued");
    eprintln!("this goes to stderr");

    // format! — returns a String instead of printing
    let s = format!("{}-{}-{}", 2026, 3, 19);
    println!("format!: {s}");

    // dbg! — prints file/line/value to stderr, returns the value
    let a = dbg!(2 + 3);        // stderr: [01b_macros.rs:..] 2 + 3 = 5
    println!("dbg returned: {a}");

    // assert! / assert_eq! / assert_ne! — panic if condition fails
    assert!(1 + 1 == 2);
    assert_eq!(2 + 3, 5, "math should work");
    assert_ne!(1, 2, "1 and 2 are different");
    println!("all assertions passed");

    // vec! — create a Vec (it's a macro, not a function)
    let v = vec![1, 2, 3];
    println!("vec!: {v:?}");

    // todo! / unimplemented! — mark incomplete code (panics if reached)
    fn _not_done_yet() -> i32 { todo!("implement me") }
    fn _also_not_done() -> i32 { unimplemented!() }
    println!("todo!/unimplemented! compile fine, panic only if called");

    // unreachable! — tells compiler a branch should never be hit
    let x: u8 = 5;
    let label = match x {
        0     => "zero",
        1..=9 => "single digit",
        _     => unreachable!("u8 is always 0-255 so above arms cover all single digits"),
    };
    println!("unreachable! label: {label}");

    // stringify! — turns tokens into a &str literal at compile time
    let code = stringify!(let x = 1 + 2);
    println!("stringify!: \"{code}\"");

    // concat! — join string literals at compile time (no runtime alloc)
    let greeting = concat!("Hello", ", ", "world", "!");
    println!("concat!: {greeting}");

    // cfg! — conditional compilation query as a bool expression
    let is_debug = cfg!(debug_assertions);
    println!("cfg!(debug_assertions) = {is_debug}");

    // line! / column! / file! — source location baked in at compile time
    println!("this line is: {}", line!());
    println!("in file: {}", file!());
}
