// Chapter 17 - Async/Await: futures, async fn, manual executor (no cargo needed)
// rustc --edition 2021 15_async.rs && ./15_async
//
// NOTE: Real async Rust uses a runtime (Tokio, async-std) — installed via cargo.
// Here we build a minimal single-threaded executor from scratch using std only,
// which is enough to demonstrate all the async/await syntax and concepts.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::sync::{Arc, Mutex};

// ----------------------------------------------------------------
// Minimal executor — polls futures to completion on one thread.
// Good enough for futures that don't do real I/O (always Ready).
// ----------------------------------------------------------------

fn dummy_waker() -> Waker {
    fn no_op(_: *const ()) {}
    fn clone_ptr(ptr: *const ()) -> RawWaker { RawWaker::new(ptr, &VTABLE) }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_ptr, no_op, no_op, no_op);
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = dummy_waker();
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(val) => return val,
            Poll::Pending    => {} // spin (fine for non-I/O futures)
        }
    }
}

// Run multiple futures, polling each round-robin until all finish
fn run_all(mut futures: Vec<Pin<Box<dyn Future<Output = ()>>>>) {
    let waker = dummy_waker();
    let mut cx = Context::from_waker(&waker);
    while !futures.is_empty() {
        futures.retain_mut(|f| {
            match f.as_mut().poll(&mut cx) {
                Poll::Ready(_) => false,   // done, remove
                Poll::Pending  => true,    // keep polling
            }
        });
    }
}

// ----------------------------------------------------------------
// ASYNC FUNCTIONS — syntax and composition
// ----------------------------------------------------------------

// async fn always returns impl Future<Output = T>
async fn add(a: i32, b: i32) -> i32 {
    a + b  // just like a normal fn body, but can use .await inside
}

async fn greet(name: &str) -> String {
    let msg = format!("Hello, {name}!");
    msg
}

// .await suspends the current future and polls the inner one
async fn composed() -> i32 {
    let x = add(3, 4).await;   // suspend here until add completes
    let y = add(x, 10).await;
    y
}

// async block — creates an anonymous future inline
async fn uses_async_block() -> i32 {
    let future = async { 42 };   // async block = inline future
    future.await
}

// ----------------------------------------------------------------
// FUTURES RETURNING Result (very common in real code)
// ----------------------------------------------------------------

async fn parse_number(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|e| e.to_string())
}

async fn double_parse(s: &str) -> Result<i32, String> {
    let n = parse_number(s).await?;  // ? works inside async fn
    Ok(n * 2)
}

// ----------------------------------------------------------------
// MANUAL Future IMPLEMENTATION — shows what async desugars to
// ----------------------------------------------------------------

struct CountDown {
    count: u32,
}

impl Future for CountDown {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<String> {
        if self.count == 0 {
            Poll::Ready(String::from("liftoff!"))
        } else {
            println!("    T-{} ...", self.count);
            self.count -= 1;
            Poll::Pending  // not ready yet, will be polled again
        }
    }
}

// ----------------------------------------------------------------
// SHARED STATE across async tasks (Arc<Mutex>)
// ----------------------------------------------------------------

async fn increment(counter: Arc<Mutex<u32>>, id: u32) {
    let mut lock = counter.lock().unwrap();
    *lock += 1;
    println!("    task {id}: counter = {}", *lock);
}

// ----------------------------------------------------------------
// Simulated async with Pending — like real I/O, completes after N polls
// ----------------------------------------------------------------

struct DelayedValue {
    polls_remaining: u32,
    value: i32,
}

impl Future for DelayedValue {
    type Output = i32;
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<i32> {
        if self.polls_remaining == 0 {
            Poll::Ready(self.value)
        } else {
            self.polls_remaining -= 1;
            Poll::Pending
        }
    }
}

async fn await_delayed(delay: u32, value: i32) -> i32 {
    DelayedValue { polls_remaining: delay, value }.await
}

// ----------------------------------------------------------------
// CONCURRENT execution — run_all polls futures interleaved
// ----------------------------------------------------------------

async fn task(id: u32, steps: u32) {
    let value = await_delayed(steps, id as i32 * 10).await;
    println!("    task {id} finished with value {value}");
}

// ----------------------------------------------------------------
// MAIN
// ----------------------------------------------------------------

fn main() {
    // --- Basic async fn ---
    println!("=== Basic async fn ===");
    let sum = block_on(add(10, 32));
    println!("  add(10, 32) = {sum}");

    let msg = block_on(greet("Rust"));
    println!("  greet = {msg}");

    let val = block_on(composed());
    println!("  composed = {val}");

    let val = block_on(uses_async_block());
    println!("  async block = {val}");

    // --- async + Result + ? ---
    println!("\n=== async + Result ===");
    println!("  double_parse('21') = {:?}", block_on(double_parse("21")));
    println!("  double_parse('xx') = {:?}", block_on(double_parse("xx")));

    // --- Manual Future ---
    println!("\n=== Manual Future (Poll::Pending) ===");
    let countdown = CountDown { count: 3 };
    let result = block_on(countdown);
    println!("  {result}");

    // --- Shared state across tasks ---
    println!("\n=== Shared state ===");
    let counter = Arc::new(Mutex::new(0u32));
    for id in 0..4 {
        block_on(increment(Arc::clone(&counter), id));
    }
    println!("  final counter: {}", *counter.lock().unwrap());

    // --- Concurrent interleaved execution ---
    println!("\n=== Concurrent tasks (interleaved polling) ===");
    // tasks with different delays → run_all interleaves them
    run_all(vec![
        Box::pin(task(1, 2)),
        Box::pin(task(2, 0)),
        Box::pin(task(3, 1)),
    ]);
    // output order reflects polling order, not creation order

    // --- Async closure (via async block) ---
    println!("\n=== Async closures (async block) ===");
    let make_future = |x: i32| async move { x * x };
    println!("  3² = {}", block_on(make_future(3)));
    println!("  5² = {}", block_on(make_future(5)));

    // --- Chaining with .await in sequence ---
    println!("\n=== Sequential .await chain ===");
    async fn pipeline(input: i32) -> i32 {
        let a = await_delayed(1, input * 2).await;
        let b = await_delayed(1, a + 5).await;
        b
    }
    println!("  pipeline(10) = {}", block_on(pipeline(10)));

    println!("\nNote: in production, use Tokio or async-std (via cargo) for:");
    println!("  - real I/O (network, files)");
    println!("  - timer/sleep support");
    println!("  - true concurrent task scheduling");
}
