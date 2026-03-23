// Async TCP and UDP networking using non-blocking sockets + a manual executor.
// Demonstrates how real async runtimes (Tokio) work under the hood.
// rustc --edition 2021 17_async_networking.rs && ./17_async_networking
//
// Architecture:
//   • Sockets are put into non-blocking mode → operations return WouldBlock
//     instead of blocking the thread.
//   • Custom async wrappers loop { try op → WouldBlock → yield to executor }.
//   • run_all() interleaves server and client futures on ONE thread — no threads.
//   • In a real runtime (Tokio), the executor uses epoll/kqueue instead of
//     spinning, and wakers notify it when the socket is ready.

use std::future::Future;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket, Shutdown, SocketAddr};
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

// ================================================================
// MINIMAL EXECUTOR
// ================================================================

fn dummy_waker() -> Waker {
    fn no_op(_: *const ()) {}
    fn clone_ptr(p: *const ()) -> RawWaker { RawWaker::new(p, &VTABLE) }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_ptr, no_op, no_op, no_op);
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

/// Block the current thread until `future` completes.
#[allow(dead_code)]
fn block_on<F: Future>(future: F) -> F::Output {
    let mut f = Box::pin(future);
    let waker = dummy_waker();
    let mut cx = Context::from_waker(&waker);
    loop {
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending  => {}
        }
    }
}

/// Poll all futures round-robin until every one completes.
fn run_all(mut tasks: Vec<Pin<Box<dyn Future<Output = ()>>>>) {
    let waker = dummy_waker();
    let mut cx = Context::from_waker(&waker);
    while !tasks.is_empty() {
        tasks.retain_mut(|f| {
            matches!(f.as_mut().poll(&mut cx), Poll::Pending)
        });
    }
}

// ================================================================
// BUILDING BLOCK: YieldOnce
// Returns Poll::Pending on the first poll, Poll::Ready(()) on the next.
// Used inside async loops to give other tasks a turn.
// ================================================================

struct YieldOnce(bool);
impl YieldOnce { fn new() -> Self { YieldOnce(false) } }

impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();   // ask executor to poll us again
            Poll::Pending
        }
    }
}

// Yield N times (lets other tasks make N steps before we continue)
async fn yield_times(n: usize) {
    for _ in 0..n { YieldOnce::new().await; }
}

// ================================================================
// ASYNC SOCKET HELPERS
// ================================================================
// Each helper loops: try the non-blocking operation → if WouldBlock, yield
// and retry next poll → if success or real error, return.

async fn async_accept(listener: &TcpListener) -> io::Result<(TcpStream, SocketAddr)> {
    loop {
        match listener.accept() {
            Ok(pair)                                        => return Ok(pair),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

async fn async_read(stream: &mut TcpStream, buf: &mut [u8]) -> io::Result<usize> {
    loop {
        match stream.read(buf) {
            Ok(n)                                           => return Ok(n),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

async fn async_write_all(stream: &mut TcpStream, data: &[u8]) -> io::Result<()> {
    let mut written = 0;
    while written < data.len() {
        match stream.write(&data[written..]) {
            Ok(n)                                           => written += n,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
    Ok(())
}

async fn async_read_all(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 256];
    loop {
        match stream.read(&mut tmp) {
            Ok(0)                                           => return Ok(buf),   // EOF
            Ok(n)                                           => buf.extend_from_slice(&tmp[..n]),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

async fn async_recv_from(sock: &UdpSocket, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
    loop {
        match sock.recv_from(buf) {
            Ok(pair)                                        => return Ok(pair),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

async fn async_recv(sock: &UdpSocket, buf: &mut [u8]) -> io::Result<usize> {
    loop {
        match sock.recv(buf) {
            Ok(n)                                           => return Ok(n),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

async fn async_send_to(sock: &UdpSocket, data: &[u8], addr: SocketAddr) -> io::Result<usize> {
    loop {
        match sock.send_to(data, addr) {
            Ok(n)                                           => return Ok(n),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

async fn async_send(sock: &UdpSocket, data: &[u8]) -> io::Result<usize> {
    loop {
        match sock.send(data) {
            Ok(n)                                           => return Ok(n),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => YieldOnce::new().await,
            Err(e)                                          => return Err(e),
        }
    }
}

// ================================================================
// TCP DEMO
// ================================================================

async fn tcp_server_task(listener: TcpListener) {
    println!("server: listening on {}", listener.local_addr().unwrap());

    // Put listener into non-blocking mode so accept() returns WouldBlock
    // instead of blocking the whole thread (and starving the client task).
    listener.set_nonblocking(true).unwrap();

    // --- ACCEPT ---
    let (mut stream, peer) = async_accept(&listener).await.unwrap();
    println!("server: accepted connection from {peer}");

    stream.set_nonblocking(true).unwrap();

    // --- RECEIVE ---
    let mut buf = [0u8; 256];
    let n = async_read(&mut stream, &mut buf).await.unwrap();
    println!("server: received {} bytes: \"{}\"", n, String::from_utf8_lossy(&buf[..n]));

    // --- SEND ---
    async_write_all(&mut stream, b"hello from async server").await.unwrap();
    println!("server: sent response");

    // --- SHUTDOWN ---
    // .ok() — peer may have already disconnected, which is fine.
    stream.shutdown(Shutdown::Both).ok();
    println!("server: connection closed");

    // listener dropped here → OS closes the server socket
}

async fn tcp_client_task() {
    // Yield a few times first so the server task gets to its accept() call.
    yield_times(5).await;

    // --- CONNECT ---
    // connect() completes synchronously (OS does the handshake).
    // Even if server hasn't called accept() yet, the OS buffers the SYN.
    let mut stream = TcpStream::connect("127.0.0.1:17890").unwrap();
    stream.set_nonblocking(true).unwrap();
    println!("client: connected to server");

    // --- SEND ---
    async_write_all(&mut stream, b"hello from async client").await.unwrap();
    println!("client: sent data");

    // Signal EOF so server's read returns cleanly
    stream.shutdown(Shutdown::Write).unwrap();

    // --- RECEIVE ---
    let data = async_read_all(&mut stream).await.unwrap();
    println!("client: received \"{}\"", String::from_utf8_lossy(&data));

    // --- CLOSE ---
    // Write side already shut down above; dropping closes the socket.
    drop(stream);
    println!("client: socket closed");
}

fn tcp_demo() {
    println!("=== Async TCP ===");
    let listener = TcpListener::bind("127.0.0.1:17890").unwrap();
    run_all(vec![
        Box::pin(tcp_server_task(listener)),
        Box::pin(tcp_client_task()),
    ]);
}

// ================================================================
// UDP DEMO — unconnected (send_to / recv_from)
// ================================================================

async fn udp_server_task(sock: UdpSocket) {
    println!("udp server: bound to {}", sock.local_addr().unwrap());
    sock.set_nonblocking(true).unwrap();

    let mut buf = [0u8; 256];

    // --- RECEIVE (with sender address) ---
    let (n, sender) = async_recv_from(&sock, &mut buf).await.unwrap();
    println!("udp server: received {n} bytes from {sender}: \"{}\"",
             String::from_utf8_lossy(&buf[..n]));

    // --- SEND TO sender ---
    let sent = async_send_to(&sock, b"pong", sender).await.unwrap();
    println!("udp server: sent {sent} bytes to {sender}");

    // drop = close
    drop(sock);
    println!("udp server: socket closed");
}

async fn udp_client_task() {
    yield_times(3).await;

    // Client binds to any port, server is at fixed port
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_nonblocking(true).unwrap();
    let client_addr = sock.local_addr().unwrap();
    println!("udp client: bound to {client_addr}");

    let server: SocketAddr = "127.0.0.1:17891".parse().unwrap();

    // --- SEND ---
    async_send_to(&sock, b"ping", server).await.unwrap();
    println!("udp client: sent ping to {server}");

    // --- RECEIVE ---
    let mut buf = [0u8; 64];
    let (n, from) = async_recv_from(&sock, &mut buf).await.unwrap();
    println!("udp client: received {} bytes from {}: \"{}\"",
             n, from, String::from_utf8_lossy(&buf[..n]));

    drop(sock);
    println!("udp client: socket closed");
}

fn udp_unconnected_demo() {
    println!("\n=== Async UDP (unconnected send_to / recv_from) ===");
    let server_sock = UdpSocket::bind("127.0.0.1:17891").unwrap();
    run_all(vec![
        Box::pin(udp_server_task(server_sock)),
        Box::pin(udp_client_task()),
    ]);
}

// ================================================================
// UDP DEMO — connected (send / recv after connect)
// ================================================================

async fn udp_conn_server(sock: UdpSocket) {
    sock.set_nonblocking(true).unwrap();
    let mut buf = [0u8; 256];
    let (n, peer) = async_recv_from(&sock, &mut buf).await.unwrap();
    println!("  udp-conn server: \"{}\" from {peer}",
             String::from_utf8_lossy(&buf[..n]));
    async_send_to(&sock, b"ack", peer).await.unwrap();
}

async fn udp_conn_client(server_addr: SocketAddr) {
    yield_times(3).await;

    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    sock.set_nonblocking(true).unwrap();

    // connect() sets the default peer — filters incoming packets to that addr
    sock.connect(server_addr).unwrap();
    println!("  udp-conn client: 'connected' to {server_addr}");

    // send() uses the connected address
    async_send(&sock, b"hello connected async UDP").await.unwrap();
    println!("  udp-conn client: sent");

    // recv() only accepts packets from the connected peer
    let mut buf = [0u8; 64];
    let n = async_recv(&sock, &mut buf).await.unwrap();
    println!("  udp-conn client: received \"{}\"",
             String::from_utf8_lossy(&buf[..n]));
}

fn udp_connected_demo() {
    println!("\n=== Async UDP (connected send / recv) ===");
    let server_sock = UdpSocket::bind("127.0.0.1:17892").unwrap();
    let server_addr = server_sock.local_addr().unwrap();
    run_all(vec![
        Box::pin(udp_conn_server(server_sock)),
        Box::pin(udp_conn_client(server_addr)),
    ]);
}

// ================================================================
// MAIN
// ================================================================

fn main() {
    tcp_demo();
    udp_unconnected_demo();
    udp_connected_demo();

    println!("\nNote: in production use Tokio:");
    println!("  tokio::net::TcpListener  — uses epoll/kqueue, not spinning");
    println!("  tokio::net::UdpSocket");
    println!("  #[tokio::main] async fn main()");
}
