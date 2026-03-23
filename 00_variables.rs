// Chapter 3.1 & 3.2 - Variables, mutability, data types
// rustc 00_variables.rs && ./00_variables

fn main() {
    // --- Immutable vs mutable ---
    let x = 5;
    let mut y = 10;
    y += 1;
    println!("immutable x={x}, mutable y={y}"); // name!() is a macro

    // --- Shadowing (can change type) ---
    let spaces = "   ";
    let spaces = spaces.len(); // shadows previous, now usize
    println!("shadowed spaces={spaces}");

    // --- Constants (must have type, uppercase by convention) ---
    const MAX_POINTS: u32 = 100_000;
    println!("constant MAX_POINTS={MAX_POINTS}");

    // --- Integer types ---
    let a: i8  = -128;
    let b: u8  = 255;
    let c: i32 = -2_000_000;
    let d: u64 = 18_446_744_073_709_551_615;
    let hex  = 0xff;
    let octal = 0o77;
    let binary = 0b1111_0000;
    let byte: u8 = b'A'; // byte literal
    println!("ints: {a} {b} {c} {d} | {hex} {octal} {binary} {byte}");

    // --- Float types ---
    let f1: f64 = 3.141_592_653;
    let f2: f32 = 2.718;
    println!("floats: {f1} {f2}");

    // --- Boolean ---
    let t: bool = true;
    let f: bool = !t;
    println!("bool: {t} {f}");

    // --- Char (Unicode scalar, single quotes) ---
    let letter: char = 'R';
    let emoji:  char = '🦀';
    println!("char: {letter} {emoji}");

    // --- Tuple: fixed-length, mixed types ---
    let tup: (i32, f64, bool) = (500, 6.4, true);
    let (tx, ty, tz) = tup;              // destructuring
    println!("tuple destructured: {tx} {ty} {tz}");
    println!("tuple index access: tup.0={}", tup.0);

    // --- Array: fixed-length, same type (stack-allocated) ---
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    let arr_another = [1, 2, 3, 4, 5];   // inferred as [i32; 5], i32 is the default for numbers
    let zeroes = [0; 4];                 // [0, 0, 0, 0]
    println!("array[2]={}, zeroes={:?}", arr[2], zeroes);
}

// // - normal comment
// /// - doc comment, will go to the docs for the thing below
// //! - doc commnet for the module or entier file, at the beginning
