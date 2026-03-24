// Chapter 19 - Advanced: unsafe, advanced traits, type aliases, fn pointers, closures
// rustc 14_advanced.rs && ./14_advanced

use std::fmt;
use std::ops::Add;

fn main() {
    unsafe_rust();
    advanced_traits();
    advanced_types();
    fn_pointers_and_closures();
}

// ----------------------------------------------------------------
// UNSAFE RUST
// ----------------------------------------------------------------
fn unsafe_rust() {
    println!("=== Unsafe Rust ===");

    // Raw pointers: *const T (immutable) and *mut T (mutable)
    // Creating raw pointers is safe; dereferencing requires unsafe block
    let mut x = 42i32;
    let r1 = &x as *const i32;        // raw immutable pointer
    let r2 = &mut x as *mut i32;      // raw mutable pointer

    unsafe {
        println!("  *r1 = {}", *r1);
        *r2 = 100;
        println!("  *r2 after write = {}", *r2);
    }

    // Arbitrary memory address (do not actually dereference this in real code)
    let _dangerous_ptr: *const u8 = 0x12345 as *const u8;
    // unsafe { let _val = *dangerous_ptr; } // would be UB

    // Unsafe function
    unsafe fn dangerous(p: *const i32) -> i32 {
        *p
    }
    let val = unsafe { dangerous(&x as *const i32) };
    println!("  unsafe fn result: {val}");

    // Safe abstraction over unsafe code (common pattern)
    fn split_at_mid(slice: &[i32], mid: usize) -> (&[i32], &[i32]) {
        let len = slice.len();
        assert!(mid <= len);
        let ptr = slice.as_ptr();
        unsafe {
            (
                std::slice::from_raw_parts(ptr, mid),
                std::slice::from_raw_parts(ptr.add(mid), len - mid),
            )
        }
    }
    let arr = [1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mid(&arr, 3);
    println!("  split_at_mid: {left:?} | {right:?}");

    // Static mutable variable (unsafe to access — potential data races)
    static mut COUNTER: u32 = 0;
    unsafe {
        COUNTER += 1;
        println!("  COUNTER = {COUNTER}");
    }

    // extern "C" — calling C functions (FFI)
    extern "C" {
        fn abs(x: i32) -> i32;
    }
    let neg = -7i32;
    let result = unsafe { abs(neg) };
    println!("  C abs({neg}) = {result}");
}

// ----------------------------------------------------------------
// ADVANCED TRAITS
// ----------------------------------------------------------------

// Associated types vs generics:
// Associated type = one impl per type (Iterator has one Item)
// Generic = many impls possible (Add<i32>, Add<f64>, etc.)

trait Container {
    type Item;                   // associated type
    fn first(&self) -> Option<&Self::Item>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool { self.len() == 0 }  // default using another method
}

struct Stack<T>(Vec<T>);

impl<T> Container for Stack<T> {
    type Item = T;
    fn first(&self) -> Option<&T> { self.0.first() }
    fn len(&self) -> usize { self.0.len() }
}

// Operator overloading via default generic parameter
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Millimeters(f64);

// Add Millimeters to Meters → result is Millimeters
impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, rhs: Meters) -> Millimeters {
        Millimeters(self.0 + rhs.0 * 1000.0)
    }
}

// Fully qualified syntax: disambiguate same-named methods
trait Pilot    { fn fly(&self); }
trait Wizard   { fn fly(&self); }
struct Human;
impl Pilot  for Human { fn fly(&self) { println!("  Pilot: flying a plane"); } }
impl Wizard for Human { fn fly(&self) { println!("  Wizard: flying on broom"); } }
impl Human            { fn fly(&self) { println!("  Human: waving arms");     } }

// Supertraits — OutlinePrint requires Display
trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let s = self.to_string();   // available via Display supertrait
        let border = "*".repeat(s.len() + 4);
        println!("  {border}");
        println!("  * {s} *");
        println!("  {border}");
    }
}

struct Wrapper(i32);
impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Wrapper({})", self.0)
    }
}
impl OutlinePrint for Wrapper {}

// Newtype pattern — implement external trait on external type
// (circumvents the orphan rule: can't impl Display for Vec<T> directly)
struct WrapVec(Vec<String>);

impl fmt::Display for WrapVec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn advanced_traits() {
    println!("\n=== Advanced Traits ===");

    let mut s = Stack(vec![]);
    s.0.push(1); s.0.push(2); s.0.push(3);
    println!("  first: {:?}, len: {}, empty: {}", s.first(), s.len(), s.is_empty());

    let a = Millimeters(500.0);
    let b = Meters(1.0);
    println!("  500mm + 1m = {:?}", a + b);

    // Fully qualified disambiguation
    let person = Human;
    person.fly();                        // calls Human::fly
    Pilot::fly(&person);                 // calls Pilot::fly
    Wizard::fly(&person);               // calls Wizard::fly
    <Human as Pilot>::fly(&person);     // fully qualified (same as above)

    // Supertraits
    let w = Wrapper(42);
    w.outline_print();

    // Newtype
    let wv = WrapVec(vec![String::from("one"), String::from("two")]);
    println!("  WrapVec: {wv}");
}

// ----------------------------------------------------------------
// ADVANCED TYPES
// ----------------------------------------------------------------

// Type alias — synonym, not a distinct type
type Thunk = Box<dyn Fn() -> String>;   // long type given a short name
type Result<T> = std::result::Result<T, String>; // common pattern in modules

// Newtype for type safety — Meters ≠ Millimeters at compile time (defined above)

// Never type ! — functions that never return (diverge)
fn diverge(msg: &str) -> ! {
    panic!("{msg}"); // panic! returns !, so this compiles
}

// ?Sized — accept both sized and unsized types
fn print_it<T: fmt::Display + ?Sized>(val: &T) {
    println!("  val: {val}");
}

fn advanced_types() {
    println!("\n=== Advanced Types ===");

    // Type alias
    let greet: Thunk = Box::new(|| String::from("hello from thunk"));
    println!("  thunk: {}", greet());

    let _: Result<i32> = Ok(42);
    let _: Result<i32> = Err(String::from("oops"));

    // Never type: ! coerces to any type, so it can appear in match arms
    // (we don't actually call diverge here to avoid panic, but the type works)
    fn safe_or_die(ok: bool) -> i32 {
        if ok { 42 } else { diverge("not ok") } // diverge() -> ! coerces to i32
    }
    println!("  safe_or_die(true) = {}", safe_or_die(true));

    // ?Sized works with str (unsized) and String (sized)
    print_it("hello str");            // &str
    print_it(&String::from("world")); // &String
    print_it(&42i32);                 // &i32
}

// ----------------------------------------------------------------
// FUNCTION POINTERS AND RETURNING CLOSURES
// ----------------------------------------------------------------

// fn pointer type: `fn(i32) -> i32` — unlike closures, it's a type not a trait
fn double(x: i32) -> i32 { x * 2 }
fn triple(x: i32) -> i32 { x * 3 }

fn apply_fn(f: fn(i32) -> i32, x: i32) -> i32 { f(x) }

// fn pointers implement Fn/FnMut/FnOnce so they work as closures too
fn apply_closure<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }

// Returning closures — must use impl Fn or Box<dyn Fn>
fn make_op(kind: &str) -> impl Fn(i32) -> i32 + '_ {
    // impl Fn works when we return a single concrete closure type
    // (can't branch on kind here if branches return different types)
    move |x| if kind == "double" { x * 2 } else { x + 1 }
}

// Box<dyn Fn> lets you return different closure types at runtime
fn make_op_boxed(kind: u8) -> Box<dyn Fn(i32) -> i32> {
    match kind {
        0 => Box::new(|x| x + 1),
        1 => Box::new(|x| x * 2),
        _ => Box::new(|x| -x),
    }
}

fn fn_pointers_and_closures() {
    println!("\n=== Fn Pointers & Returning Closures ===");

    // Function pointers
    let op: fn(i32) -> i32 = double;
    println!("  fn ptr double(5) = {}", op(5));

    // Store fn pointers in array
    let ops: [fn(i32) -> i32; 2] = [double, triple];
    for f in ops { print!("{}  ", f(4)); }
    println!();

    // fn pointer passed as Fn trait bound
    println!("  apply_closure(double, 6) = {}", apply_closure(double, 6));
    println!("  apply_closure(|x| x+1, 6) = {}", apply_closure(|x| x + 1, 6));

    // Enum variant constructors as fn pointers
    #[derive(Debug)]
    enum Color { Red, Custom(u8, u8, u8) }
    let colors: Vec<Color> = vec![Color::Red, Color::Custom(1, 2, 3)];
    // Custom is fn(u8,u8,u8)->Color, usable as fn pointer:
    let make_custom: fn(u8,u8,u8) -> Color = Color::Custom;
    let c = make_custom(10, 20, 30);
    println!("  enum ctor fn ptr: {c:?}");
    println!("  colors: {colors:?}");

    // Returning closures
    let d = make_op("double");
    let o = make_op("other");
    println!("  make_op double(5) = {}", d(5));
    println!("  make_op other(5)  = {}", o(5));

    // Boxed dynamic closures
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = (0..3).map(make_op_boxed).collect();
    for (i, op) in ops.iter().enumerate() {
        println!("  boxed op[{i}](10) = {}", op(10));
    }

    // Higher-order: map with fn pointer vs closure
    let nums = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = nums.iter().map(|&x| double(x)).collect();
    let as_strings: Vec<String> = nums.iter().map(|n| n.to_string()).collect();
    println!("  doubled: {doubled:?}");
    println!("  strings: {as_strings:?}");
}
