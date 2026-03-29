/// ## 3. Control flow
/// 
/// **FizzBuzz with loop labels**
/// Print numbers 1–100 with the classic FizzBuzz rules.
/// - Use a `for` loop over a range.
/// - Add a twist: after printing "FizzBuzz", continue an outer labeled loop that groups numbers in batches of 10, printing a separator line after each batch.
/// - Use `break` with a value from a `loop` to compute the total count of "Fizz" occurrences.
/// 
/// **Target features:** `for`, `loop`, `while`, loop labels (`'outer:`), `break` with value, `if`/`else if`/`else` as expressions.

fn main() {
    let mut i = 0;
    let last_iter = 'outer: loop {
        for j in i*10+1..i*10+10+1 {
            if j % 3 == 0 && j % 5 == 0 {
                println!("{:0>2}: {}", j, "FizzBuzz");
                break 'outer j;
            } else if j % 3 == 0 {
                println!("{:0>2}: {}", j, "Fizz");

            } else if j % 5 == 0 {
                println!("{:0>2}: {}", j, "Buzz");
            } else {
                println!("{:0>2}", j);
            };
        }
        println!("------------");
        i += 1;
    };
    println!();
    println!("Total number of Fizz occurrences: {}", last_iter / 3);
}
