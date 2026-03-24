# Concurrency, Async & Networking Exercises

These assume you're comfortable with everything in `00_basic` and `01_advanced`.
Networking exercises require `std` only. Async exercises can use the minimal
executor pattern from `snippets/02_concurrency_async_networking/01_async.rs`
(copy it in — no Cargo/Tokio needed).

---

## 1. Threads & channels

**Parallel map-reduce**
Implement a function:
```rust
fn parallel_sum(numbers: Vec<i64>, num_threads: usize) -> i64
```
that:
- Splits `numbers` into `num_threads` chunks (handle uneven sizes).
- Spawns one thread per chunk using `thread::spawn` with a `move` closure.
- Each thread sends its partial sum back through an `mpsc` channel.
- The main thread collects results and returns the total.
- All threads must be joined before the function returns.

Then write a second version using `Arc<Mutex<i64>>` as shared accumulator instead of channels. Compare both approaches in comments: when would each be preferable?

**Bonus:** Use `Arc<Mutex<Vec<(usize, i64)>>>` to collect (chunk_index, partial_sum) pairs in arbitrary order and verify the total is correct.

**Target features:** `thread::spawn`, `move` closures, `JoinHandle`, `mpsc::channel`, `tx.send` / `rx.recv`, `Arc::clone`, `Mutex::lock`, `MutexGuard`.

---

## 2. Shared state with threads

**Work queue**
Implement a fixed-size thread pool that processes jobs from a shared queue.
- Use `Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send + 'static>>>>` as the job queue.
- Spawn N worker threads; each loops: lock the queue, pop a job, release the lock, execute the job.
- Use an `Arc<Mutex<bool>>` shutdown flag — set it to `true` when all jobs are submitted, so workers exit when the queue is empty and the flag is set.
- Spawn 20 jobs that each compute `fibonacci(n)` for different `n` values and store results in an `Arc<Mutex<Vec<(u32, u64)>>>`.
- Wait for all workers to finish (join all handles) and print results sorted by `n`.

**Target features:** `Arc<Mutex<VecDeque<…>>>`, `FnOnce() + Send + 'static`, thread shutdown patterns, `Condvar` (optional alternative to spinning), `thread::sleep` for testing.

---

## 3. Async basics

**Async retry**
Write an async function:
```rust
async fn retry<F, Fut, T, E>(attempts: u32, f: F) -> Result<T, E>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, E>>,
```
that calls `f()` up to `attempts` times, returning the first `Ok`, or the last `Err` if all fail.

Use it to wrap a simulated fallible async operation (a function that succeeds only on the 3rd call, using a shared counter via `Arc<Mutex<u32>>`).

Then write an async pipeline:
1. `async fn fetch_ids() -> Vec<u32>` — returns a hardcoded list
2. `async fn fetch_item(id: u32) -> String` — simulates work using `DelayedValue` from the snippets
3. `async fn process_all(ids: Vec<u32>) -> Vec<String>` — calls `fetch_item` for each id sequentially with `.await`

Run everything with `block_on`.

**Target features:** `async fn`, `.await`, `Future` trait bounds, `?` in async functions, generic async functions, `Arc<Mutex>` in async context.

---

## 4. TCP echo server

**Echo server + client**
Using only `std::net`, implement:

**Server:** `fn run_echo_server(addr: &str, max_clients: usize)`
- Binds a `TcpListener`.
- In an accept loop, handles up to `max_clients` connections.
- For each connection: reads all bytes, echoes them back verbatim, then shuts down.
- Each connection is handled in its own thread (spawn a new thread per accepted stream).

**Client:** `fn run_client(addr: &str, message: &str) -> String`
- Connects, sends the message, shuts down the write side, reads the echo response.

In `main`:
- Start the server in a background thread.
- Send 5 clients concurrently (each in its own thread), each with a different message.
- Collect all responses and assert each equals its sent message.

**Bonus:** Add a per-connection read timeout using `TcpStream::set_read_timeout`.

**Target features:** `TcpListener::bind`, `listener.accept()`, `TcpStream::connect`, `Read`/`Write` traits, `Shutdown`, `thread::spawn`, `mpsc` for collecting results, `set_read_timeout`.

---

## 5. UDP ping-pong

**Latency measurement**
Write a UDP "ping-pong" benchmark:

**Server:**
- Binds to a fixed port.
- In a loop: receives a datagram, echoes it back to the sender, increments a message counter.
- After receiving a special `"STOP"` message, prints total messages handled and exits.

**Client:**
- Sends N ping messages (`"ping-0"`, `"ping-1"`, …) to the server, one at a time.
- For each, records the time before sending and after receiving the pong using `std::time::Instant`.
- After all pings, sends `"STOP"`.
- Computes and prints: min, max, and average round-trip time in microseconds.

Run server and client on separate threads in `main`.

**Target features:** `UdpSocket::bind`, `recv_from`, `send_to`, `set_read_timeout` (to avoid blocking forever if a packet is lost), `std::time::Instant`, `Duration::as_micros`, `mpsc` for synchronising thread start.
