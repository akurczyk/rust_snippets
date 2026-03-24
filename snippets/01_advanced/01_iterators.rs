// Chapter 13.2 - Iterators: lazy sequences, adapters, consumers, custom iterators
// rustc 10_iterators.rs && ./10_iterators

// --- Custom iterator ---
struct Counter {
    count: u32,
    max:   u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Counter { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // ----------------------------------------------------------------
    // THREE ITERATOR VARIANTS
    // ----------------------------------------------------------------
    // iter()       → &T    (borrows,      v still usable after)
    // iter_mut()   → &mut T (mutably borrows)
    // into_iter()  → T     (consumes,     v moved into iterator)

    // --- iter() ---
    for x in v.iter() {
        print!("{x} ");
    }
    println!("← iter()");

    // --- iter_mut() ---
    let mut v2 = vec![1, 2, 3];
    for x in v2.iter_mut() {
        *x *= 10;
    }
    println!("iter_mut result: {v2:?}");

    // --- into_iter() ---
    let v3 = vec!["a", "b", "c"];
    for s in v3.into_iter() {  // v3 is consumed
        print!("{s} ");
    }
    println!("← into_iter()");

    // ----------------------------------------------------------------
    // ITERATOR ADAPTERS (lazy — chain them, then consume)
    // ----------------------------------------------------------------

    // map: transform each element
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("map doubled:    {doubled:?}");

    // filter: keep elements matching predicate
    let evens: Vec<&i32> = v.iter().filter(|&&x| x % 2 == 0).collect();
    println!("filter evens:   {evens:?}");

    // map + filter chained
    let result: Vec<i32> = v.iter()
        .filter(|&&x| x % 2 != 0)
        .map(|&x| x * x)
        .collect();
    println!("odd squares:    {result:?}");

    // enumerate: pairs each element with its index
    for (i, val) in v.iter().enumerate().take(3) {
        println!("  [{i}] = {val}");
    }

    // zip: combine two iterators element-by-element
    let letters = ['a', 'b', 'c', 'd', 'e'];
    let pairs: Vec<_> = v.iter().zip(letters.iter()).collect();
    println!("zip:            {pairs:?}");

    // flat_map: map then flatten (one level)
    let words = vec!["hello world", "foo bar"];
    let chars: Vec<&str> = words.iter().flat_map(|s| s.split_whitespace()).collect();
    println!("flat_map words: {chars:?}");

    // take / skip
    let first3: Vec<_> = v.iter().take(3).collect();
    let skip3:  Vec<_> = v.iter().skip(3).take(3).collect();
    println!("take(3):        {first3:?}");
    println!("skip(3)take(3): {skip3:?}");

    // chain: concatenate two iterators
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    let chained: Vec<_> = a.iter().chain(b.iter()).collect();
    println!("chain:          {chained:?}");

    // flatten: one level of nesting removed
    let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
    let flat: Vec<_> = nested.iter().flatten().collect();
    println!("flatten:        {flat:?}");

    // peekable: look at next without consuming
    let mut iter = v.iter().peekable();
    let peeked = iter.peek().copied();
    let nexted = iter.next().copied();
    println!("peek: {peeked:?}, next: {nexted:?}");

    // ----------------------------------------------------------------
    // CONSUMING ADAPTERS (trigger evaluation)
    // ----------------------------------------------------------------

    let sum: i32    = v.iter().sum();
    let product: i32 = v.iter().product();
    let count        = v.iter().count();
    let max          = v.iter().max();
    let min          = v.iter().min();
    println!("sum={sum} product={product} count={count} max={max:?} min={min:?}");

    // fold: general reduction (accumulator + element → accumulator)
    let sum2: i32 = v.iter().fold(0, |acc, &x| acc + x);
    println!("fold sum: {sum2}");

    // any / all: short-circuit boolean checks
    println!("any > 5:  {}", v.iter().any(|&x| x > 5));
    println!("all > 0:  {}", v.iter().all(|&x| x > 0));

    // find / position
    let found    = v.iter().find(|&&x| x > 7);
    let position = v.iter().position(|&x| x > 7);
    println!("find > 7: {found:?}, position: {position:?}");

    // collect into different types
    let set: std::collections::HashSet<i32> = v.iter().copied().collect();
    println!("into HashSet: {set:?}");

    let as_string: String = ['R', 'u', 's', 't'].iter().collect();
    println!("chars to String: {as_string}");

    // ----------------------------------------------------------------
    // CUSTOM ITERATOR
    // ----------------------------------------------------------------

    let counter = Counter::new(5);
    let vals: Vec<u32> = counter.collect();
    println!("Counter: {vals:?}");

    // Custom iterator with standard adapters
    let sum_of_pairs: u32 = Counter::new(5)
        .zip(Counter::new(5).skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    println!("sum of paired products (div by 3): {sum_of_pairs}");

    // ----------------------------------------------------------------
    // RANGES AS ITERATORS
    // ----------------------------------------------------------------

    let squares: Vec<u32> = (1..=5).map(|x| x * x).collect();
    println!("squares 1..=5: {squares:?}");

    let fizzbuzz: Vec<String> = (1..=15).map(|n| match (n % 3, n % 5) {
        (0, 0) => String::from("FizzBuzz"),
        (0, _) => String::from("Fizz"),
        (_, 0) => String::from("Buzz"),
        _      => n.to_string(),
    }).collect();
    println!("fizzbuzz: {fizzbuzz:?}");
}
