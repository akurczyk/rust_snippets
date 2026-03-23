// Chapter 4.1, 4.2, 4.3 - Ownership, borrowing, slices
// rustc 03_ownership.rs && ./03_ownership

fn main() {
    // ----------------------------------------------------------------
    // OWNERSHIP
    // ----------------------------------------------------------------

    // Stack types implement Copy; assignment copies the value
    let x = 5;
    let y = x;
    println!("copy: x={x}, y={y}"); // both valid

    // Heap types (String) move on assignment; original is no longer valid
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved into s2
    // println!("{s1}"); // would be a compile error
    println!("moved: s2={s2}");

    // Clone for a deep copy
    let s3 = s2.clone();
    println!("clone: s2={s2}, s3={s3}");

    // ----------------------------------------------------------------
    // REFERENCES & BORROWING
    // ----------------------------------------------------------------

    // Immutable reference: borrow without taking ownership
    let s4 = String::from("world");
    let len = calculate_length(&s4);    // pass reference
    println!("'{s4}' has length {len}"); // s4 still valid

    // Mutable reference
    let mut s5 = String::from("hello");
    append_world(&mut s5);
    println!("after mutation: {s5}");

    // Multiple immutable refs are OK; can't mix mutable + immutable
    let s6 = String::from("data");
    let r1 = &s6;
    let r2 = &s6;
    println!("two immutable refs: {r1}, {r2}");
    // r1 and r2 no longer used here → mutable ref is now allowed:
    let r3 = &s6;
    println!("r3={r3}");

    // ----------------------------------------------------------------
    // SLICES
    // ----------------------------------------------------------------

    // String slice &str
    let sentence = String::from("hello world");
    let first = first_word(&sentence);
    println!("first word: '{first}'");

    // Explicit slice syntax
    let hello = &sentence[0..5];
    let world = &sentence[6..];
    println!("slices: '{hello}' '{world}'");

    // Array slice &[T]
    let arr = [1, 2, 3, 4, 5];
    let mid: &[i32] = &arr[1..4];
    println!("array slice: {mid:?}");

    // Passing slice to function (works for both String and &str literals)
    println!("first_word of literal: '{}'", first_word("foo bar baz"));
}

fn calculate_length(s: &String) -> usize {
    s.len() // s is a reference; no ownership taken
}

fn append_world(s: &mut String) {
    s.push_str(", world");
}

// Accept &str so it works with both String slices and &str literals
fn first_word(s: &str) -> &str {
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}
