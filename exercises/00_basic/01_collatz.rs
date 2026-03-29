/// ## 2. Functions
/// 
/// **Collatz sequence**
/// Write a function `collatz(n: u64) -> u64` that returns the number of steps to reach 1 following the Collatz rule (if even: n/2, if odd: 3n+1).
/// - Use a nested helper function `is_even(n: u64) -> bool` inside `collatz`.
/// - Return the step count using the expression-return style (no explicit `return`).
/// - In `main`, call it for a few starting values and print the results.
/// 
/// **Target features:** function definitions, nested functions, parameters, expression return, `u64`.

fn collatz(n: u64) -> u64 {
    fn is_even(n: u64) -> bool {
        n % 2 == 0
    }

    println!("is_even({}) -> {}", n, is_even(n));

    if is_even(n) {
        n / 2
    }
    else {
        (3 * n) + 1
    }
}

fn main() {
    for i in 0..20 {
        println!("collatz({}): {}", i, collatz(i));
    }
}
