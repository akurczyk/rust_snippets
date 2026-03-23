// Chapter 13.1 - Closures: anonymous functions that capture their environment
// rustc 09_closures.rs && ./09_closures

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn apply_mut<F: FnMut() -> i32>(mut f: F) -> i32 {
    f() + f() // calls twice, mutating captured state
}

fn apply_once<F: FnOnce() -> String>(f: F) -> String {
    f() // can only call once — consumes captured value
}

// Return a closure (use impl Fn or Box<dyn Fn>)
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n   // `move` takes ownership of n
}

fn make_multiplier(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x * n)
}

fn main() {
    // --- Basic closure syntax ---
    let add_one  = |x: i32| x + 1;              // explicit types
    let double   = |x| x * 2;                    // inferred types
    let greet    = || println!("hello!");         // no args

    println!("add_one(5)  = {}", add_one(5));
    println!("double(7)   = {}", double(7));
    greet();

    // --- Capture by immutable borrow (Fn) ---
    let factor = 10;
    let scale = |x| x * factor;         // borrows `factor`
    println!("scale(3) = {}", scale(3));
    println!("factor still valid: {factor}");

    // --- Capture by mutable borrow (FnMut) ---
    let mut count = 0;
    let mut increment = || { count += 1; count };
    println!("increment: {}", increment()); // 1
    println!("increment: {}", increment()); // 2
    drop(increment);                         // release borrow so we can use count again
    println!("count after: {count}");

    // --- move closure: takes ownership (FnOnce for non-Copy types) ---
    let name = String::from("Rust");
    let consume = move || format!("hello from {name}"); // name is moved in
    println!("{}", consume());
    // println!("{name}"); // would not compile — name was moved

    // --- Closures as function parameters ---
    println!("apply double to 4: {}", apply(double, 4));
    println!("apply_mut counter: {}", apply_mut({ let mut n = 0; move || { n += 1; n } }));
    println!("apply_once: {}", apply_once(|| String::from("consumed!")));

    // --- Returning closures ---
    let add5 = make_adder(5);
    let add5_again = make_adder(5);  // independent copy — each closure owns its n
    println!("add5(3)  = {}", add5(3));
    println!("add5(10) = {}", add5_again(10));

    let triple = make_multiplier(3);
    println!("triple(7) = {}", triple(7));

    // --- Storing closures in a Vec (must be same concrete type) ---
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(|x| x - 3),
    ];
    let val = 10;
    for (i, op) in ops.iter().enumerate() {
        println!("ops[{i}]({val}) = {}", op(val));
    }

    // --- Closure as callback (sort with custom comparator) ---
    let mut words = vec!["banana", "apple", "cherry", "date"];
    words.sort_by(|a, b| a.len().cmp(&b.len())); // sort by length
    println!("sorted by length: {words:?}");

    words.sort_by_key(|s| s.len()); // cleaner version
    println!("sorted by key:    {words:?}");
}
