# Advanced Exercises

These assume you're comfortable with everything in `00_basic`.

---

## 1. Closures

**Pipeline builder**
Write a struct `Pipeline<T>` that stores a `Vec<Box<dyn Fn(T) -> T>>` of transformation steps.
Implement:
- `fn new() -> Self`
- `fn add_step(mut self, f: impl Fn(T) -> T + 'static) -> Self` (builder pattern, consumes and returns self)
- `fn run(&self, input: T) -> T` — applies steps in order

Build a string pipeline in `main` that: trims whitespace, converts to uppercase, replaces spaces with underscores, and appends `"_DONE"`. The steps must be closures that capture nothing, capture by borrow, and capture by `move` — use at least one of each.

**Target features:** `Box<dyn Fn>`, `impl Fn + 'static`, `move` closures, `Fn` / `FnMut` / `FnOnce` trait bounds, builder pattern.

---

## 2. Iterators

**Lazy prime sieve**
Implement a custom `PrimeSieve` struct that implements `Iterator<Item = u64>`.
- It should yield prime numbers lazily, one at a time.
- Store already-found primes internally to test divisibility.

Then in `main`, use only iterator adapters (no explicit loops):
- Collect the first 20 primes into a `Vec`.
- Find the first prime greater than 100.
- Compute the sum of primes below 50.
- Zip the prime sequence with natural numbers to produce pairs `(n, nth_prime)` for n = 1..=10.
- Use `flat_map` to expand each prime `p` into `[p, p*p]` and collect the first 10 results.

**Target features:** custom `Iterator` impl, `next()`, `.take()`, `.find()`, `.zip()`, `.flat_map()`, `.sum()`, `.collect()`, chaining adapters without intermediate allocations.

---

## 3. Smart pointers

**Reference-counted tree**
Build an `n`-ary tree where each node holds an `i32` value and any number of children.
Requirements:
- Multiple parts of the code must be able to hold a handle to the same node (`Rc`).
- Nodes must be modifiable after creation — add children, update value (`RefCell`).
- Implement `fn sum(node: &Rc<RefCell<TreeNode>>) -> i32` recursively.
- Implement `fn depth(node: &Rc<RefCell<TreeNode>>) -> usize` recursively.
- Demonstrate that you can hold two `Rc` handles to the same child, mutate it through one handle, and observe the change through the other.
- Implement `Drop` on `TreeNode` to print a message when a node is freed; verify the output matches the expected drop order.

**Target features:** `Rc<T>`, `RefCell<T>`, `Rc<RefCell<T>>`, `Rc::clone`, `borrow()`, `borrow_mut()`, `Rc::strong_count`, `impl Drop`.

---

## 4. Patterns

**Command parser**
Define an enum `Command`:
```
Move { direction: Direction, steps: u32 }
Turn(Angle)
Jump
SetSpeed(u32)
Repeat { times: u32, cmd: Box<Command> }
```
where `Direction` is `North/South/East/West` and `Angle` is `Left/Right`.

Write `fn execute(cmd: &Command, state: &mut State)` (State has x, y, heading, speed fields).
Use exhaustive `match` with:
- Struct variant destructuring
- Tuple variant destructuring
- Guard conditions (`if` guards) to reject `Move` with 0 steps
- `@` bindings to capture the steps value while also range-testing it
- Nested pattern matching for `Repeat`

Write `fn parse(input: &str) -> Option<Command>` using `if let` chains.

**Target features:** all pattern kinds, `@` bindings, guards, nested patterns, `..` to ignore fields, `if let` / `while let`, destructuring in function params.

---

## 5. Advanced features

**Type-safe unit system**
Create newtype wrappers for physical units: `Meters(f64)`, `Seconds(f64)`, `MetersPerSecond(f64)`.
- Implement `Add`, `Sub` for same-unit types (Meters + Meters).
- Implement `Div<Seconds>` for Meters to produce MetersPerSecond.
- Implement `std::fmt::Display` for all three.
- Define a type alias `type Speed = MetersPerSecond`.
- Write an `unsafe` function `transmute_speed(raw: f64) -> MetersPerSecond` that uses a raw pointer cast and document why it is safe in a comment.
- Write a generic function `fn max_unit<T: PartialOrd + Copy>(a: T, b: T) -> T` and use it with your unit types.
- Add a supertrait `Unit: std::fmt::Display` and implement it for all three newtypes.

**Target features:** newtype pattern, `impl std::ops::Add/Sub/Div`, associated types (`type Output`), `unsafe` blocks, raw pointers, type aliases, supertraits, operator overloading.
