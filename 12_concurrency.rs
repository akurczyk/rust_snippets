// Chapter 16 - Concurrency: threads, channels, Arc<Mutex<T>>, Send + Sync
// rustc 12_concurrency.rs && ./12_concurrency

use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

fn main() {
    // ----------------------------------------------------------------
    // THREADS — spawn, move closure, join
    // ----------------------------------------------------------------
    println!("=== Threads ===");

    // Basic spawn + join
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  spawned: {i}");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..=3 {
        println!("  main:    {i}");
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap(); // wait for thread to finish

    // move closure — transfer ownership into the thread
    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        println!("  thread owns data: {data:?}");
    });
    handle.join().unwrap();
    // data is gone (moved into thread)

    // Collect results from threads
    let handles: Vec<_> = (0..4).map(|i| {
        thread::spawn(move || i * i)   // returns i*i as thread result
    }).collect();

    let results: Vec<u32> = handles.into_iter()
        .map(|h| h.join().unwrap())
        .collect();
    println!("  squared results: {results:?}");

    // ----------------------------------------------------------------
    // CHANNELS — mpsc (multiple producer, single consumer)
    // ----------------------------------------------------------------
    println!("\n=== Channels ===");

    // Single message
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        tx.send(String::from("hello from thread")).unwrap();
    });
    let msg = rx.recv().unwrap(); // blocks until message arrives
    println!("  received: {msg}");

    // try_recv: non-blocking
    let (tx2, rx2) = mpsc::channel::<i32>();
    drop(tx2); // close sender immediately
    match rx2.try_recv() {
        Ok(v)    => println!("  got: {v}"),
        Err(e)   => println!("  try_recv: {e}"),
    }

    // Multiple messages — iterate receiver until channel closes
    let (tx3, rx3) = mpsc::channel();
    thread::spawn(move || {
        let vals = vec!["one", "two", "three", "four"];
        for v in vals {
            tx3.send(v).unwrap();
            thread::sleep(Duration::from_millis(1));
        }
        // tx3 dropped here → channel closed → rx3 loop ends
    });

    print!("  messages: ");
    for received in rx3 { // iterates until sender is gone
        print!("{received} ");
    }
    println!();

    // Multiple producers (clone the sender)
    let (tx4, rx4) = mpsc::channel();
    let tx4b = tx4.clone();

    thread::spawn(move || tx4.send(("thread-A", 1)).unwrap());
    thread::spawn(move || tx4b.send(("thread-B", 2)).unwrap());

    for _ in 0..2 {
        let (src, val) = rx4.recv().unwrap();
        println!("  from {src}: {val}");
    }

    // ----------------------------------------------------------------
    // SHARED STATE — Arc<Mutex<T>>
    // ----------------------------------------------------------------
    println!("\n=== Arc<Mutex<T>> ===");

    // Arc = thread-safe Rc; Mutex = mutual exclusion lock
    let counter = Arc::new(Mutex::new(0u32));

    let handles: Vec<_> = (0..8).map(|_| {
        let counter = Arc::clone(&counter);
        thread::spawn(move || {
            let mut lock = counter.lock().unwrap(); // blocks until lock acquired
            *lock += 1;
            // MutexGuard dropped here → lock released automatically
        })
    }).collect();

    for h in handles { h.join().unwrap(); }
    println!("  counter = {}", *counter.lock().unwrap()); // should be 8

    // Arc<Mutex<Vec<T>>> — shared mutable collection
    let shared_log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

    let handles: Vec<_> = (0..4).map(|i| {
        let log = Arc::clone(&shared_log);
        thread::spawn(move || {
            log.lock().unwrap().push(format!("entry from thread {i}"));
        })
    }).collect();

    for h in handles { h.join().unwrap(); }
    let final_log = shared_log.lock().unwrap();
    println!("  log ({} entries):", final_log.len());
    for entry in final_log.iter() {
        println!("    {entry}");
    }

    // ----------------------------------------------------------------
    // COMBINING: channel for results, threads for work
    // ----------------------------------------------------------------
    println!("\n=== Thread pool pattern ===");

    let (tx, rx) = mpsc::channel();
    let inputs = vec![2u64, 4, 8, 16, 32];

    for n in inputs {
        let tx = tx.clone();
        thread::spawn(move || {
            let result = (1..=n).product::<u64>(); // factorial-ish product
            tx.send((n, result)).unwrap();
        });
    }
    drop(tx); // close last sender so rx iteration ends

    let mut results: Vec<(u64, u64)> = rx.into_iter().collect();
    results.sort_by_key(|&(n, _)| n);
    for (n, r) in results {
        println!("  product(1..={n}) = {r}");
    }
}
