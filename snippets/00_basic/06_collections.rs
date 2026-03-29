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

    // ----------------------------------------------------------------
    // OWNED vs BORROWED — &str / String, &[T] / Vec<T>
    // ----------------------------------------------------------------

    // &str  — a borrowed *view* into string data, does not own it
    // String — owns its data on the heap, can grow/shrink
    let s_str: &str = "hello";                      // lives in read-only memory, no allocation
    let s_string: String = String::from("hello");   // heap-allocated, mutable
    let s_from_owned: &str = &s_string;             // borrow String as &str (deref coercion)
    let s_from_literal: String = s_str.to_string(); // convert &str → String (allocates)
    println!("{s_str} | {s_string} | {s_from_owned} | {s_from_literal}");

    // Functions should accept &str when they only need to read:
    // this works for both string literals AND owned Strings
    fn shout(s: &str) -> String { s.to_uppercase() }
    println!("{}", shout("hello"));       // &str literal
    println!("{}", shout(&s_string));     // &String coerces to &str automatically

    // ----------------------------------------------------------------
    // ARRAY vs VEC — fixed size vs dynamic size
    // ----------------------------------------------------------------

    // Array: fixed size, lives on the stack, size is part of the type
    let arr: [i32; 4] = [1, 2, 3, 4];
    println!("arr: {:?}, len={}", arr, arr.len());

    // Vec: dynamic size, lives on the heap (ptr + len + capacity)
    let mut vec: Vec<i32> = vec![1, 2, 3, 4];
    vec.push(5);   // grows
    println!("vec: {:?}, len={}, cap={}", vec, vec.len(), vec.capacity());

    // &[T] — a slice: borrowed view over a contiguous sequence
    // works for BOTH arrays and Vecs
    let slice_from_arr: &[i32] = &arr;
    let slice_from_vec: &[i32] = &vec;
    let slice_partial:  &[i32] = &vec[1..3]; // view into part of the vec
    println!("slice_from_arr: {:?}", slice_from_arr);
    println!("slice_from_vec: {:?}", slice_from_vec);
    println!("slice_partial:  {:?}", slice_partial);  // [2, 3]

    // Functions that accept &[T] work with both arrays and Vecs
    fn sum(data: &[i32]) -> i32 { data.iter().sum() }
    println!("sum(arr) = {}", sum(&arr));
    println!("sum(vec) = {}", sum(&vec));

    // ----------------------------------------------------------------
    // CLOSURES, MAP, FILTER
    // ----------------------------------------------------------------

    // Basic closure: anonymous function (Python: lambda x: x * 2)
    let double = |x: i32| x * 2;
    println!("double(5) = {}", double(5));

    // map: transform every element  (Python: [x * 2 for x in range(5)])
    let doubled: Vec<i32> = (0..5).map(|x| x * 2).collect();
    println!("doubled: {:?}", doubled); // [0, 2, 4, 6, 8]

    // filter: keep elements matching a predicate  (Python: [x for x in range(10) if x % 2 == 0])
    // .filter() passes &i32 to the closure; |&x| destructures the reference in the argument
    let evens: Vec<i32> = (0..10).filter(|&x| x % 2 == 0).collect();
    println!("evens: {:?}", evens); // [0, 2, 4, 6, 8]

    // map + filter chained  (Python: [x*x for x in range(10) if x % 2 == 0])
    let even_squares: Vec<i32> = (0..10)
        .filter(|&x| x % 2 == 0)
        .map(|x| x * x)
        .collect();
    println!("even squares: {:?}", even_squares); // [0, 4, 16, 36, 64]

    // Closure capturing a variable from the surrounding scope
    let threshold = 5;
    let above: Vec<i32> = (0..10).filter(|&x| x > threshold).collect();
    println!("above {threshold}: {:?}", above); // [6, 7, 8, 9]

    // filter on a HashMap: collect entries where value satisfies a condition
    // .iter() yields (&K, &V); |(_, &v)| destructures the &&i32 → i32
    let grades: HashMap<&str, i32> = HashMap::from([("Alice", 90), ("Bob", 40), ("Carol", 75)]);
    let passing: HashMap<_, _> = grades.iter().filter(|(_, &v)| v >= 60).collect();
    println!("passing: {:?}", passing);
}
