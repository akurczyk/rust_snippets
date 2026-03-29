/// ## 6. Enums & match
/// 
/// **Simple expression evaluator**
/// Define an enum `Expr`:
/// ```
/// Num(f64)
/// Add(Box<Expr>, Box<Expr>)
/// Mul(Box<Expr>, Box<Expr>)
/// Neg(Box<Expr>)
/// ```
/// Write `fn eval(expr: &Expr) -> f64` using `match`.
/// In `main`, build the expression `-(3 + 4) * 2` by constructing enum variants directly, then evaluate and print it.
/// Add an `if let` to check whether the top-level expression is a `Mul`, printing a special message if so.
/// 
/// **Target features:** enums with data, `Box<T>` for recursion, `match`, `if let`, nested patterns.

#[derive(Debug)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

fn print_expr(expr: &Expr) -> String {
    match expr {
        Expr::Num(a)    => format!("{}", a),
        Expr::Add(a, b) => format!("({} + {})", print_expr(a), print_expr(b)),
        Expr::Mul(a, b) => format!("({} * {})", print_expr(a), print_expr(b)),
        Expr::Neg(a)    => format!("-{}", print_expr(a)),
    }
}

fn compute_expr(expr: &Expr) -> f64 {
    match expr {
        Expr::Num(a)    => *a,
        Expr::Add(a, b) => compute_expr(a) + compute_expr(b),
        Expr::Mul(a, b) => compute_expr(a) * compute_expr(b),
        Expr::Neg(a)    => -compute_expr(a),
    }
}

fn main() {
    let expr = Expr::Mul(
        Box::new(Expr::Neg(
            Box::new(Expr::Add(
                Box::new(Expr::Num(3.0)),
                Box::new(Expr::Num(4.0))
            )),
        )),
        Box::new(Expr::Num(2.0))
    );
    println!("expr:   {}", print_expr(&expr));
    println!("result: {}", compute_expr(&expr));
    println!();

    if let Expr::Mul(_, _) = &expr {
        println!("top-level is a multiplication");
    }
}
