// Chapter 10.1, 10.2 - Generics and Traits
// rustc 08_generics_traits.rs && ./08_generics_traits

use std::fmt;

// ----------------------------------------------------------------
// GENERIC FUNCTIONS
// ----------------------------------------------------------------

// Find the largest element in a slice (requires PartialOrd + Copy)
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0];
    for &item in list {
        if item > max {
            max = item;
        }
    }
    max
}

// Generic function with multiple type params
fn zip_pair<T, U>(a: T, b: U) -> (T, U) {
    (a, b)
}

// ----------------------------------------------------------------
// GENERIC STRUCTS
// ----------------------------------------------------------------

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// impl block for any T
impl<T: fmt::Display> Point<T> {
    fn display(&self) {
        println!("Point({}, {})", self.x, self.y);
    }
}

// impl block only for f64 specialization
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

// Struct with two different generic types
#[derive(Debug)]
struct Pair<T, U> {
    first: T,
    second: U,
}

// ----------------------------------------------------------------
// TRAITS
// ----------------------------------------------------------------

trait Summary {
    fn summarize_author(&self) -> String;

    // Default implementation (can be overridden)
    fn summarize(&self) -> String {
        format!("(Read more from {}…)", self.summarize_author())
    }
}

#[derive(Debug)]
struct Article {
    title:   String,
    author:  String,
    content: String,
}

impl Summary for Article {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    // Override default
    fn summarize(&self) -> String {
        format!("{}, by {} — {}", self.title, self.author, &self.content[..20.min(self.content.len())])
    }
}

#[derive(Debug)]
struct Tweet {
    username: String,
    content:  String,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
    // Uses the default summarize() implementation
}

// Trait bound with impl Trait syntax
fn notify(item: &impl Summary) {
    println!("[notify] {}", item.summarize());
}

// Trait bound with generic + where clause (cleaner for complex bounds)
fn notify_verbose<T>(item: &T)
where
    T: Summary + fmt::Debug,
{
    println!("[verbose] {:?} → {}", item, item.summarize());
}

// Multiple trait bounds
fn print_largest_summary<T>(items: &[T])
where
    T: Summary + PartialOrd + Copy,
{
    // largest reuses our generic function from above
    // Here we just call summarize on all items
    for item in items {
        println!("  - {}", item.summarize());
    }
}

// Return impl Trait (caller gets a Summary but doesn't know the concrete type)
fn make_tweet(username: &str, content: &str) -> impl Summary {
    Tweet {
        username: String::from(username),
        content:  String::from(content),
    }
}

// ----------------------------------------------------------------
// TRAIT WITH OPERATOR OVERLOADING (std::ops)
// ----------------------------------------------------------------

use std::ops::Add;

#[derive(Debug, Copy, Clone)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Vec2({}, {})", self.x, self.y)
    }
}

// ----------------------------------------------------------------
// MAIN
// ----------------------------------------------------------------

fn main() {
    // --- Generic functions ---
    let ints   = [34, 50, 25, 100, 65];
    let chars  = ['y', 'm', 'a', 'q'];
    println!("largest int:  {}", largest(&ints));
    println!("largest char: {}", largest(&chars));

    let p = zip_pair("hello", 42);
    println!("zip_pair: {:?}", p);

    // --- Generic structs ---
    let pi = Point { x: 1,   y: 2   };
    let pf = Point { x: 1.5, y: 2.5 };
    pi.display();
    pf.display();
    println!("distance: {:.3}", pf.distance_from_origin());

    let pair = Pair { first: "name", second: 99 };
    println!("pair: {:?}", pair);

    // --- Traits ---
    let article = Article {
        title:   String::from("Rust is amazing"),
        author:  String::from("Jane"),
        content: String::from("Rust provides memory safety without GC."),
    };
    let tweet = Tweet {
        username: String::from("rustlang"),
        content:  String::from("exciting new release!"),
    };

    println!("{}", article.summarize());
    println!("{}", tweet.summarize()); // uses default

    notify(&article);
    notify(&tweet);
    notify_verbose(&article);

    // Return impl Trait
    let t = make_tweet("user", "hello from trait");
    println!("returned tweet: {}", t.summarize());

    // --- Operator overloading via trait ---
    let a = Vec2 { x: 1.0, y: 2.0 };
    let b = Vec2 { x: 3.0, y: 4.0 };
    println!("{a} + {b} = {}", a + b);
}
