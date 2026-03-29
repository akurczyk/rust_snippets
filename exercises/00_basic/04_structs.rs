/// ## 5. Structs
/// 
/// **2D vector library**
/// Define a `Vec2` struct with `x: f64` and `y: f64`.
/// Implement:
/// - `Vec2::new(x, y) -> Vec2` (associated function)
/// - `fn add(&self, other: &Vec2) -> Vec2`
/// - `fn scale(&self, factor: f64) -> Vec2`
/// - `fn magnitude(&self) -> f64`
/// - `fn dot(&self, other: &Vec2) -> f64`
/// - `fn normalize(&self) -> Vec2`
/// 
/// Derive `Debug` and `Clone`. In `main`, construct a few vectors, chain some operations, and print results.
/// Use struct update syntax `..` to create a modified copy of a vector with only `y` changed.
/// 
/// **Target features:** `struct`, `impl`, associated functions, `&self`, `#[derive(Debug, Clone)]`, struct update syntax.

#[derive(Debug, Clone)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Vec2 {
    fn new(x: f64, y: f64) -> Self {
        Vec2 {
            x: x,
            y: y,
        }
    }

    fn add(&self, other: &Vec2) -> Vec2 {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn scale(&self, factor: f64) -> Vec2 {
        Vec2 {
            x: self.x * factor,
            y: self.y * factor,
        }
    }

    fn magnitude(&self) -> f64 {
        ((self.x * self.x) + (self.y * self.y)).sqrt()
    }

    fn dot(&self, other: &Vec2) -> f64 {
        (self.x * other.x) + (self.y * other.y)
    }

    fn normalize(&self) -> Vec2 {
        let magnitude = self.magnitude();
        Vec2 {
            x: self.x / magnitude,
            y: self.y / magnitude,
        }
    }
}

fn main() {
    let v1 = Vec2::new(10.0, 10.0);
    let v2 = Vec2::new(20.0, 0.0);

    println!("add: {:?}", v1.add(&v2));
    println!("scale: {:?}", v1.scale(2.0));
    println!("magnitude: {:?}", v1.magnitude());
    println!("dot: {:?}", v1.dot(&v2));
    println!("normalize: {:?}", v1.normalize());

    let v3 = Vec2 {
        y: 20.0,
        ..v1
    };

    println!("chain: {:?}", v1.add(&v2).add(&v3).scale(5.0).normalize());
}
