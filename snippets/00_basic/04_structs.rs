// Chapter 5.1, 5.3 - Structs, methods, associated functions
// rustc 04_structs.rs && ./04_structs

// --- Basic struct ---
#[derive(Debug)]
struct User {
    username: String,
    email:    String,
    age:      u32,
    active:   bool,
}
// #[derive(Debug)] - lets print the struct with :?

impl User {
    // Associated function (no self) – like a constructor
    fn new(username: &str, email: &str, age: u32) -> Self {
        User {
            username: String::from(username),
            email:    String::from(email),
            age,        // field init shorthand (same name as variable)
            active: true,
        }
    }

    // Method: &self = immutable borrow
    fn greeting(&self) -> String {
        format!("Hi, I'm {} ({})", self.username, self.email)
    }

    // Method: &mut self = mutable borrow
    fn deactivate(&mut self) {
        self.active = false;
    }

    // Nested helper (free function scoped inside impl is not a thing;
    // show nested fn inside a method instead)
    fn summary(&self) -> String {
        fn status_label(active: bool) -> &'static str {
            if active { "active" } else { "inactive" }
        }
        format!("{} | age {} | {}", self.username, self.age, status_label(self.active))
    }
}

// --- Tuple struct ---
#[derive(Debug)]
struct Color(u8, u8, u8);

#[derive(Debug)]
struct Point(f64, f64);

impl Point {
    fn distance_from_origin(&self) -> f64 {
        (self.0 * self.0 + self.1 * self.1).sqrt()
    }
}

// --- Unit-like struct ---
struct AlwaysEqual;

// --- Nested struct ---
#[derive(Debug)]
struct Address {
    city:    String,
    country: String,
}

#[derive(Debug)]
struct Employee {
    name:    String,
    address: Address, // nested
}

fn main() {
    // --- Create and use struct ---
    let mut alice = User::new("alice", "alice@example.com", 30);
    println!("{}", alice.greeting());
    println!("{:?}", alice);

    alice.deactivate();
    println!("{}", alice.summary());

    // --- Struct update syntax (move remaining fields from another instance) ---
    let bob = User {
        username: String::from("bob"),
        email:    String::from("bob@example.com"),
        ..alice  // copies age and active; note: alice is partially moved
    };
    println!("bob: {:?}", bob);

    // --- Tuple structs ---
    let red   = Color(255, 0, 0);
    let origin = Point(3.0, 4.0);
    println!("color={:?}, point={:?}", red, origin);
    println!("distance from origin: {}", origin.distance_from_origin());

    // Destructure tuple struct
    let Color(r, g, b) = red;
    println!("r={r} g={g} b={b}");

    // --- Unit-like struct ---
    let _ae = AlwaysEqual;

    // --- Nested struct ---
    let emp = Employee {
        name:    String::from("Carol"),
        address: Address {
            city:    String::from("Berlin"),
            country: String::from("Germany"),
        },
    };
    println!("Employee: {} lives in {}, {}", emp.name, emp.address.city, emp.address.country);
}
