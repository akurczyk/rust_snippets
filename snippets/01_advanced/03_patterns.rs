// Chapter 18 - Patterns: all placement contexts, destructuring, guards, @ bindings
// rustc 13_patterns.rs && ./13_patterns

#[derive(Debug)]
struct Point { x: i32, y: i32 }

#[derive(Debug)]
struct Color(u8, u8, u8);

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0             => "zero",
        1..=9         => "single digit",
        _             => "large",
    }
}

fn main() {
    // ----------------------------------------------------------------
    // 1. PATTERN IN let
    // ----------------------------------------------------------------
    println!("=== let patterns ===");

    let (a, b, c) = (1, 2, 3);       // tuple destructure
    println!("a={a} b={b} c={c}");

    let Point { x, y } = Point { x: 10, y: 20 };  // struct destructure
    println!("x={x} y={y}");

    let (first, .., last) = (1, 2, 3, 4, 5);  // .. skips middle
    println!("first={first} last={last}");

    // ----------------------------------------------------------------
    // 2. PATTERN IN match
    // ----------------------------------------------------------------
    println!("\n=== match patterns ===");

    // Literal patterns
    let num = 7;
    match num {
        1 => println!("one"),
        2 | 3 | 5 | 7 => println!("prime"),   // | = "or"
        13..=19        => println!("teen"),
        _              => println!("other"),
    }

    // Range patterns
    for n in [-5, 0, 3, 42] {
        println!("  {n} → {}", classify(n));
    }

    // Binding with @ (capture value while testing it)
    let num = 15;
    match num {
        n @ 1..=12  => println!("month number: {n}"),
        n @ 13..=19 => println!("teen age:     {n}"),
        n           => println!("other:        {n}"),
    }

    // Enum destructuring
    let msgs = vec![
        Message::Quit,
        Message::Move { x: 5, y: 10 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 0, 128),
    ];
    for msg in &msgs {
        match msg {
            Message::Quit                  => println!("  Quit"),
            Message::Move { x, y }        => println!("  Move to ({x},{y})"),
            Message::Write(text)           => println!("  Write: {text}"),
            Message::ChangeColor(r, g, b)  => println!("  Color: rgb({r},{g},{b})"),
        }
    }

    // Tuple matching
    let pair = (true, 42);
    match pair {
        (true, n) if n > 0  => println!("  true and positive: {n}"),
        (true, _)            => println!("  true and non-positive"),
        (false, _)           => println!("  false"),
    }

    // Nested pattern
    let nested = Some(Point { x: 3, y: -5 });
    match nested {
        Some(Point { x: 0, y }) => println!("  on y-axis at {y}"),
        Some(Point { x, y: 0 }) => println!("  on x-axis at {x}"),
        Some(Point { x, y })    => println!("  at ({x},{y})"),
        None                     => println!("  no point"),
    }

    // ----------------------------------------------------------------
    // 3. GUARD CONDITIONS (if guard after pattern)
    // ----------------------------------------------------------------
    println!("\n=== match guards ===");

    let num = Some(7);
    match num {
        Some(x) if x < 0 => println!("  negative: {x}"),
        Some(x) if x % 2 == 0 => println!("  even: {x}"),
        Some(x) => println!("  odd positive: {x}"),
        None    => println!("  none"),
    }

    // Guard with | (guard applies to all alternatives)
    let x = 5;
    let y = false;
    match x {
        4 | 5 | 6 if y => println!("  4-6 and y"),
        4 | 5 | 6      => println!("  4-6 but not y: {x}"),
        _              => println!("  other"),
    }

    // ----------------------------------------------------------------
    // 4. if let / else if let chains
    // ----------------------------------------------------------------
    println!("\n=== if let / else if let ===");

    let favorite_color: Option<&str> = None;
    let age: Result<u8, _> = "34".parse();

    if let Some(color) = favorite_color {
        println!("  Using {color}");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("  age > 30, using purple");
        } else {
            println!("  using orange");
        }
    } else {
        println!("  using blue");
    }

    // ----------------------------------------------------------------
    // 5. while let
    // ----------------------------------------------------------------
    println!("\n=== while let ===");

    let mut stack = vec![1, 2, 3, 4, 5];
    print!("  popped: ");
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();

    // ----------------------------------------------------------------
    // 6. for loops with destructuring
    // ----------------------------------------------------------------
    println!("\n=== for with destructuring ===");

    let points = vec![Point { x: 1, y: 2 }, Point { x: 3, y: 4 }];
    for Point { x, y } in &points {
        println!("  ({x},{y})");
    }

    let pairs = vec![(0, 'a'), (1, 'b'), (2, 'c')];
    for (i, ch) in &pairs {
        println!("  [{i}] = {ch}");
    }

    // ----------------------------------------------------------------
    // 7. Function parameter patterns
    // ----------------------------------------------------------------
    println!("\n=== function parameter patterns ===");

    fn print_point(&Point { x, y }: &Point) {  // destructure in the param
        println!("  point: ({x},{y})");
    }
    print_point(&Point { x: 10, y: 20 });

    fn add_tuple((a, b): (i32, i32)) -> i32 { a + b }
    println!("  add_tuple: {}", add_tuple((3, 4)));

    // ----------------------------------------------------------------
    // 8. Ignoring values
    // ----------------------------------------------------------------
    println!("\n=== ignoring values ===");

    let (_, second, _) = (1, 2, 3);   // _ ignores, not bound
    println!("  second={second}");

    let arr = [1, 2, 3, 4, 5];
    if let [first, .., last] = arr {   // slice pattern
        println!("  first={first} last={last}");
    }

    // Struct with .. to skip remaining fields
    let p = Point { x: 0, y: 7 };
    let Point { x, .. } = p;
    println!("  only x={x}");

    // ----------------------------------------------------------------
    // 9. Reference patterns
    // ----------------------------------------------------------------
    println!("\n=== reference patterns ===");

    let values = vec![1, 2, 3];
    // Without ref pattern — & in pattern to auto-deref
    for &val in &values {
        print!("{val} ");
    }
    println!();

    // ref creates a reference in a binding
    let name = String::from("Rust");
    let ref r = name;   // r is &String, name is not moved
    println!("  ref: {r}, original still valid: {name}");
}
