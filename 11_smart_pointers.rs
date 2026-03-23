// Chapter 15 - Smart pointers: Box, Rc, RefCell, Deref, Drop
// rustc 11_smart_pointers.rs && ./11_smart_pointers

use std::cell::RefCell;
use std::rc::Rc;
use std::ops::Deref;

// ----------------------------------------------------------------
// Box<T> — heap allocation, enables recursive types
// ----------------------------------------------------------------

// Recursive type (would be infinite size without Box)
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn new() -> Self { List::Nil }

    fn push(self, val: i32) -> Self {
        List::Cons(val, Box::new(self))
    }

    fn sum(&self) -> i32 {
        match self {
            List::Nil           => 0,
            List::Cons(v, rest) => v + rest.sum(),
        }
    }
}

// ----------------------------------------------------------------
// Custom smart pointer — implementing Deref
// ----------------------------------------------------------------

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> Self {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

// ----------------------------------------------------------------
// Custom Drop
// ----------------------------------------------------------------

struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("  [Drop] releasing '{}'", self.name);
    }
}

// ----------------------------------------------------------------
// Rc<T> — multiple owners, single thread
// ----------------------------------------------------------------

#[derive(Debug)]
enum SharedList {
    Cons(i32, Rc<SharedList>),
    Nil,
}

// ----------------------------------------------------------------
// RefCell<T> — runtime borrow checking (interior mutability)
// ----------------------------------------------------------------

// Example: a trait that only exposes &self, but we need mutation inside
trait Messenger {
    fn send(&self, msg: &str);
}

struct Logger {
    log: RefCell<Vec<String>>,
}

impl Logger {
    fn new() -> Self {
        Logger { log: RefCell::new(Vec::new()) }
    }
    fn messages(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

impl Messenger for Logger {
    fn send(&self, msg: &str) {
        // `self` is &self (immutable ref) but we can mutate through RefCell
        self.log.borrow_mut().push(msg.to_string());
    }
}

// ----------------------------------------------------------------
// Rc<RefCell<T>> — multiple owners + mutation
// ----------------------------------------------------------------

#[derive(Debug)]
struct Node {
    value:    i32,
    children: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(value: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Node { value, children: vec![] }))
    }

    fn add_child(parent: &Rc<RefCell<Node>>, child: Rc<RefCell<Node>>) {
        parent.borrow_mut().children.push(child);
    }
}

fn main() {
    // ----------------------------------------------------------------
    // Box<T>
    // ----------------------------------------------------------------
    println!("=== Box<T> ===");

    // Simple heap allocation
    let b = Box::new(42);
    println!("boxed value: {b}");   // Deref coercion: Box<i32> → i32

    // Box with recursive list
    let list = List::new().push(3).push(2).push(1);
    println!("list: {:?}", list);
    println!("sum:  {}", list.sum());

    // Box for trait objects (dynamic dispatch)
    let shapes: Vec<Box<dyn std::fmt::Debug>> = vec![
        Box::new(42i32),
        Box::new("hello"),
        Box::new(vec![1, 2, 3]),
    ];
    for s in &shapes { println!("  {:?}", s); }

    // ----------------------------------------------------------------
    // Deref & Deref coercion
    // ----------------------------------------------------------------
    println!("\n=== Deref ===");

    let x = 5;
    let y = MyBox::new(x);
    println!("*y == x: {}", *y == x);  // *y calls Deref then *

    // Deref coercion chain: &MyBox<String> → &String → &str
    let s = MyBox::new(String::from("hello"));
    fn greet(name: &str) { println!("Hello, {name}!"); }
    greet(&s);  // &MyBox<String> automatically coerced to &str

    // ----------------------------------------------------------------
    // Drop
    // ----------------------------------------------------------------
    println!("\n=== Drop ===");
    {
        let _r1 = Resource { name: String::from("file-handle") };
        let _r2 = Resource { name: String::from("db-connection") };
        println!("  resources created, leaving scope...");
        // dropped in reverse order: r2 then r1
    }

    // Early drop with std::mem::drop
    let r3 = Resource { name: String::from("lock") };
    println!("  dropping r3 early...");
    drop(r3); // explicit; r3.drop() would be a compile error (double-free risk)
    println!("  r3 already gone");

    // ----------------------------------------------------------------
    // Rc<T>
    // ----------------------------------------------------------------
    println!("\n=== Rc<T> ===");

    let tail = Rc::new(SharedList::Cons(10, Rc::new(SharedList::Nil)));
    println!("ref count after tail:  {}", Rc::strong_count(&tail));

    let _b = SharedList::Cons(3, Rc::clone(&tail));
    println!("ref count after b:     {}", Rc::strong_count(&tail));

    {
        let _c = SharedList::Cons(4, Rc::clone(&tail));
        println!("ref count after c:     {}", Rc::strong_count(&tail));
    } // _c dropped here

    println!("ref count after c drop: {}", Rc::strong_count(&tail));

    // ----------------------------------------------------------------
    // RefCell<T>
    // ----------------------------------------------------------------
    println!("\n=== RefCell<T> ===");

    let logger = Logger::new();
    logger.send("first message");
    logger.send("second message");
    println!("logged: {:?}", logger.messages());

    // Direct RefCell usage
    let data = RefCell::new(vec![1, 2, 3]);
    {
        let mut borrow = data.borrow_mut();
        borrow.push(4);
    } // mutable borrow released here
    println!("data after push: {:?}", data.borrow());

    // ----------------------------------------------------------------
    // Rc<RefCell<T>> — shared mutable state
    // ----------------------------------------------------------------
    println!("\n=== Rc<RefCell<T>> ===");

    let root  = Node::new(1);
    let child1 = Node::new(2);
    let child2 = Node::new(3);

    Node::add_child(&root, Rc::clone(&child1));
    Node::add_child(&root, Rc::clone(&child2));
    Node::add_child(&child1, Node::new(4)); // child1 also has a child

    // Multiple handles to the same child
    println!("child1 ref count: {}", Rc::strong_count(&child1));
    println!("root value: {}", root.borrow().value);
    println!("root children count: {}", root.borrow().children.len());

    // Mutate through any Rc handle
    child2.borrow_mut().value = 99;
    let val = root.borrow().children[1].borrow().value;
    println!("child2 value via root: {val}");
}
