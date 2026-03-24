// Chapter 8.1, 8.2, 8.3 - Vec, String, HashMap
// rustc 06_collections.rs && ./06_collections

use std::collections::HashMap;

fn main() {
    // ----------------------------------------------------------------
    // VECTOR
    // ----------------------------------------------------------------

    // Create
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);

    let v2 = vec![10, 20, 30, 40, 50]; // macro shorthand

    // Access – indexing (panics on out-of-bounds)
    println!("v[1] = {}", v[1]);

    // Access – .get() returns Option (safe)
    match v2.get(10) {
        Some(val) => println!("got {val}"),
        None      => println!("index out of bounds (safe)"),
    }

    // Iterate immutably
    print!("v2: ");
    for x in &v2 { print!("{x} "); }
    println!();

    // Iterate mutably
    let mut v3 = vec![1, 2, 3];
    for x in &mut v3 { *x *= 10; }
    println!("v3 after mutation: {v3:?}");

    // Iterate with index
    for (i, val) in v2.iter().enumerate() {
        print!("[{i}]={val} ");
    }
    println!();

    // Vec of enums to store mixed types
    #[derive(Debug)]
    enum Cell { Int(i32), Float(f64), Text(String) }

    let row = vec![
        Cell::Int(42),
        Cell::Float(3.14),
        Cell::Text(String::from("hello")),
    ];
    println!("mixed row: {row:?}");

    // ----------------------------------------------------------------
    // STRING
    // ----------------------------------------------------------------

    // Create
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');             // push single char
    s.push_str("world");
    println!("built string: {s}");

    let s2 = String::from("foo");
    let s3 = String::from("bar");
    let s4 = s2 + &s3;       // + operator; s2 moved, s3 borrowed
    println!("concatenated: {s4}");

    // format! macro (no ownership moves)
    let s5 = String::from("tic");
    let s6 = String::from("tac");
    let s7 = String::from("toe");
    let s8 = format!("{s5}-{s6}-{s7}");
    println!("format: {s8}");

    // Iterate over chars
    print!("chars: ");
    for c in "Здравствуйте".chars() { print!("{c} "); }
    println!();

    // Iterate over bytes
    print!("bytes of 'abc': ");
    for b in "abc".bytes() { print!("{b} "); }
    println!();

    // String length in bytes vs chars
    let emoji = "🦀🌍";
    println!("'{}' bytes={} chars={}", emoji, emoji.len(), emoji.chars().count());

    // Contains / replace / split
    let text = String::from("hello world");
    println!("contains 'world': {}", text.contains("world"));
    println!("replaced: {}", text.replace("world", "Rust"));
    let words: Vec<&str> = text.split_whitespace().collect();
    println!("words: {words:?}");

    // ----------------------------------------------------------------
    // HASHMAP
    // ----------------------------------------------------------------

    // Create and insert
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Alice"), 10);
    scores.insert(String::from("Bob"),   20);
    scores.insert(String::from("Alice"), 30); // overwrites

    // Access with .get() → Option<&V>
    let name = String::from("Alice");
    match scores.get(&name) {
        Some(score) => println!("{name}: {score}"),
        None        => println!("{name} not found"),
    }

    // Access with copied() to avoid &i32
    let score = scores.get("Bob").copied().unwrap_or(0);
    println!("Bob: {score}");

    // Iterate (order not guaranteed)
    for (k, v) in &scores {
        println!("  {k} → {v}");
    }

    // Entry API: insert only if key is absent
    scores.entry(String::from("Carol")).or_insert(50);
    scores.entry(String::from("Alice")).or_insert(99); // Alice already exists, no change
    println!("after entry API: {scores:?}");

    // Word frequency counter (classic entry pattern)
    let text = "hello world hello rust world hello";
    let mut freq: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        let count = freq.entry(word).or_insert(0);
        *count += 1;
    }
    println!("word freq: {freq:?}");
}
