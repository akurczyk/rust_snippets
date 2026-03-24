// Chapter 3.5 - Control flow: if, loop, while, for, ranges
// rustc 02_control_flow.rs && ./02_control_flow

fn main() {
    // --- if / else if / else ---
    let n = 7;
    if n < 0 {
        println!("{n} is negative");
    } else if n == 0 {
        println!("zero");
    } else {
        println!("{n} is positive");
    }

    // if as an expression (both arms must have same type)
    let label = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {label}");

    // --- loop: infinite loop, break with value ---
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // break returns a value
        }
    };
    println!("loop result={result}");

    // --- loop labels (break/continue outer loop) ---
    'outer: for i in 0..3 {
        for j in 0..3 {
            if i == 1 && j == 1 {
                break 'outer;
            }
            print!("({i},{j}) ");
        }
    }
    println!();

    // --- while ---
    let mut n = 3;
    while n > 0 {
        print!("{n} ");
        n -= 1;
    }
    println!("liftoff!");

    // --- for over array reference ---
    let arr = [10, 20, 30, 40, 50];
    for elem in &arr {
        print!("{elem} ");
    }
    println!();

    // --- for with index using enumerate ---
    for (i, val) in arr.iter().enumerate() {
        print!("[{i}]={val} ");
    }
    println!();

    // --- for over a range ---
    for i in 1..=5 {      // inclusive range 1..=5
        print!("{i} ");
    }
    println!();

    // --- for in reverse ---
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!("go!");

    // --- while let ---
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!("(stack empty)");
}
