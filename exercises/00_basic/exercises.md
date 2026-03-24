# Basic Exercises

Work through these roughly in order — each one builds on what came before.

---

## 1. Variables & types

**Temperature converter**
Write a program that converts a Celsius temperature to Fahrenheit and Kelvin.
- Store the Celsius value as `f64`.
- Use a constant for absolute zero offset (273.15).
- Shadow the original variable to produce a rounded integer version of the Fahrenheit result.
- Print all three values with `println!`.

**Target features:** `let`, `let mut`, `const`, shadowing, numeric types, type annotations.

---

## 2. Functions

**Collatz sequence**
Write a function `collatz(n: u64) -> u64` that returns the number of steps to reach 1 following the Collatz rule (if even: n/2, if odd: 3n+1).
- Use a nested helper function `is_even(n: u64) -> bool` inside `collatz`.
- Return the step count using the expression-return style (no explicit `return`).
- In `main`, call it for a few starting values and print the results.

**Target features:** function definitions, nested functions, parameters, expression return, `u64`.

---

## 3. Control flow

**FizzBuzz with loop labels**
Print numbers 1–100 with the classic FizzBuzz rules.
- Use a `for` loop over a range.
- Add a twist: after printing "FizzBuzz", continue an outer labeled loop that groups numbers in batches of 10, printing a separator line after each batch.
- Use `break` with a value from a `loop` to compute the total count of "Fizz" occurrences.

**Target features:** `for`, `loop`, `while`, loop labels (`'outer:`), `break` with value, `if`/`else if`/`else` as expressions.

---

## 4. Ownership & borrowing

**Word statistics**
Write a function `word_stats(text: &str) -> (usize, usize, usize)` that returns (word count, char count, longest word length) without taking ownership of the string.
- Write a second function `longest_word<'a>(text: &'a str) -> &'a str` that returns a string slice to the longest word (no allocation).
- In `main`, demonstrate that the original `String` is still usable after calling both functions.
- Try creating one mutable and one immutable reference at the same time and observe the compiler error, then fix it.

**Target features:** `&str`, `&String`, string slices, lifetime annotations (`'a`), multiple borrows, move vs borrow.

---

## 5. Structs

**2D vector library**
Define a `Vec2` struct with `x: f64` and `y: f64`.
Implement:
- `Vec2::new(x, y) -> Vec2` (associated function)
- `fn add(&self, other: &Vec2) -> Vec2`
- `fn scale(&self, factor: f64) -> Vec2`
- `fn magnitude(&self) -> f64`
- `fn dot(&self, other: &Vec2) -> f64`
- `fn normalize(&self) -> Vec2`

Derive `Debug` and `Clone`. In `main`, construct a few vectors, chain some operations, and print results.
Use struct update syntax `..` to create a modified copy of a vector with only `y` changed.

**Target features:** `struct`, `impl`, associated functions, `&self`, `#[derive(Debug, Clone)]`, struct update syntax.

---

## 6. Enums & match

**Simple expression evaluator**
Define an enum `Expr`:
```
Num(f64)
Add(Box<Expr>, Box<Expr>)
Mul(Box<Expr>, Box<Expr>)
Neg(Box<Expr>)
```
Write `fn eval(expr: &Expr) -> f64` using `match`.
In `main`, build the expression `-(3 + 4) * 2` by constructing enum variants directly, then evaluate and print it.
Add an `if let` to check whether the top-level expression is a `Mul`, printing a special message if so.

**Target features:** enums with data, `Box<T>` for recursion, `match`, `if let`, nested patterns.

---

## 7. Collections

**Student grade tracker**
- Store student names and scores in a `HashMap<String, Vec<u32>>` (a student can have multiple scores).
- Write functions:
  - `add_score(map: &mut HashMap<…>, name: &str, score: u32)` — use the entry API
  - `average(scores: &[u32]) -> f64`
  - `top_student(map: &HashMap<…>) -> Option<(&str, f64)>`
- Collect all averages into a `Vec<(String, f64)>`, sort it by score descending, and print a leaderboard.

**Target features:** `HashMap`, entry API (`or_insert_with`), `Vec`, `sort_by`, `Option`, iterators (`.iter()`, `.map()`, `.max_by()`).

---

## 8. Error handling

**CSV parser**
Write a function `parse_row(line: &str) -> Result<(String, u32, f64), String>` that parses a line of the form `"Alice,30,9.5"` into (name, age, score).
- Define a custom error enum `ParseError` with variants for missing fields, invalid integer, and invalid float.
- Implement `std::fmt::Display` for it.
- Use `?` to propagate errors inside the function (implement `From` conversions as needed).
- In `main`, process a slice of test lines with both valid and invalid data, collecting successes into a `Vec` and printing errors for failures.

**Target features:** custom error type, `impl Display`, `impl From`, `Result`, `?` operator, `match`, `unwrap_or_else`.

---

## 9. Generics & traits

**Generic sorted collection**
Define a trait `Sortable` with a method `sort_items(&mut self)`.
Implement a generic struct `SortedVec<T: Ord + Clone>` that:
- wraps a `Vec<T>`
- implements `Sortable`
- provides `fn insert(&mut self, item: T)` that inserts and immediately re-sorts
- provides `fn median(&self) -> Option<T>` (returns middle element, cloned)

Write a function `print_all<T: std::fmt::Display>(items: &[T])` and use it to print the contents.
Test with both `i32` and `String`.

**Target features:** generics, trait definitions, `impl Trait for Type`, trait bounds (`T: Ord + Clone`), `where` clauses, `impl Trait` in function args.

---

## 10. Macros

**`assert_approx_eq!` macro**
Write a declarative macro `assert_approx_eq!($a:expr, $b:expr, $tol:expr)` that panics with a descriptive message if `|a - b| > tol`.
Use `stringify!` to include the original expressions in the error message.
Write a second macro `timed!($label:expr, $block:expr)` that wraps a block, measures wall-clock time using `std::time::Instant`, and prints `"$label took Xms"`.
Test both macros in `main`.

**Target features:** `macro_rules!`, `$x:expr`, `$label:expr`, multiple arms, `stringify!`, using standard library inside macros.
