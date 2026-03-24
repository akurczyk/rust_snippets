// Synchronous TCP and UDP networking: server sockets, client connections,
// send, receive, and proper close/shutdown.
// rustc 16_networking.rs && ./16_networking

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket, Shutdown, SocketAddr};
use std::thread;
use std::sync::mpsc;
use std::time::Duration;

// ----------------------------------------------------------------
// TCP
// ----------------------------------------------------------------
//
// Server side:  bind → listen (implicit) → accept → read → write → shutdown
// Client side:  connect → write → read → shutdown

fn tcp_demo() -> io::Result<()> {
    println!("=== TCP ===");

    // --- SERVER SOCKET ---
    // Bind before spawning so the port is guaranteed open when client connects.
    let listener = TcpListener::bind("127.0.0.1:17878")?;
    println!("server: listening on {}", listener.local_addr()?);

    // Signal channel: server sends client's address back to main after accept.
    let (tx, rx) = mpsc::channel::<SocketAddr>();

    let server_handle = thread::spawn(move || -> io::Result<()> {
        // accept() blocks until a client connects.
        // Returns a TcpStream for this connection + the client's socket address.
        let (mut stream, peer_addr) = listener.accept()?;
        println!("server: accepted connection from {peer_addr}");
        tx.send(peer_addr).unwrap();

        // --- RECEIVE ---
        let mut buf = [0u8; 256];
        let n = stream.read(&mut buf)?;
        println!("server: received {} bytes: {:?}", n, &buf[..n]);
        let msg = String::from_utf8_lossy(&buf[..n]);
        println!("server: message = \"{msg}\"");

        // --- SEND ---
        let response = b"hello from server";
        stream.write_all(response)?;
        println!("server: sent {} bytes", response.len());

        // --- CLOSE / SHUTDOWN ---
        // Shutdown::Write signals EOF to the peer; Shutdown::Both closes immediately.
        // Use .ok() — peer may have already disconnected, which is not an error.
        stream.shutdown(Shutdown::Both).ok();
        println!("server: connection shut down");

        // listener is dropped here → OS closes the server socket
        Ok(())
    });

    // --- CLIENT ---
    // Connect to the server. Blocks until the three-way handshake completes.
    let mut client = TcpStream::connect("127.0.0.1:17878")?;
    println!("client: connected, local addr = {}", client.local_addr()?);

    // --- SEND ---
    let msg = b"hello from client";
    client.write_all(msg)?;
    println!("client: sent {} bytes", msg.len());

    // Shutdown write so server's read() returns 0 (EOF) cleanly.
    client.shutdown(Shutdown::Write)?;

    // --- RECEIVE ---
    let mut buf = Vec::new();
    client.read_to_end(&mut buf)?;
    println!("client: received {} bytes: \"{}\"", buf.len(), String::from_utf8_lossy(&buf));

    // --- CLOSE ---
    // Write side already shut down above. Dropping the stream closes the socket.
    drop(client);
    println!("client: socket closed");

    let _peer = rx.recv().unwrap(); // just sync with server thread
    server_handle.join().unwrap()?;
    Ok(())
}

// ----------------------------------------------------------------
// TCP — multiple clients (accept loop)
// ----------------------------------------------------------------

fn tcp_server_loop_demo() -> io::Result<()> {
    println!("\n=== TCP accept loop ===");

    let listener = TcpListener::bind("127.0.0.1:17882")?;
    // set_nonblocking could be used here for a non-blocking accept loop;
    // instead we send a known number of clients and break after that.
    let addr = listener.local_addr()?;

    // set a short read timeout so accept doesn't block forever
    // (using incoming() iterator which calls accept internally)
    let num_clients = 3usize;
    let (ready_tx, ready_rx) = mpsc::channel();

    let server = thread::spawn(move || -> io::Result<()> {
        ready_tx.send(()).unwrap();
        let mut count = 0;
        // listener.incoming() is an iterator that calls accept() each iteration
        for stream in listener.incoming() {
            let mut stream = stream?;
            // read_to_end reads until client sends EOF (via shutdown(Write))
            // A single read() is not guaranteed to return all bytes.
            let mut buf = Vec::new();
            stream.read_to_end(&mut buf)?;
            let msg = String::from_utf8_lossy(&buf);
            println!("  server: got \"{msg}\" from {}", stream.peer_addr()?);
            write!(stream, "ack-{count}")?;
            stream.shutdown(Shutdown::Both).ok();
            count += 1;
            if count == num_clients { break; }
        }
        println!("  server: handled {count} clients");
        Ok(())
    });

    ready_rx.recv().unwrap();
    thread::sleep(Duration::from_millis(5)); // let server enter accept

    for i in 0..num_clients {
        let mut s = TcpStream::connect(addr)?;
        write!(s, "client-{i}")?;
        s.shutdown(Shutdown::Write)?;
        let mut resp = String::new();
        s.read_to_string(&mut resp)?;
        println!("  client-{i}: response = \"{resp}\"");
    }

    server.join().unwrap()?;
    Ok(())
}

// ----------------------------------------------------------------
// UDP — unconnected (sendto / recvfrom)
// ----------------------------------------------------------------
//
// UDP has no connection; every packet carries the sender's address.
// Server side: bind → recv_from → send_to → close (drop)
// Client side: bind (any port) → send_to → recv_from → close (drop)

fn udp_unconnected_demo() -> io::Result<()> {
    println!("\n=== UDP (unconnected) ===");

    let server_socket = UdpSocket::bind("127.0.0.1:17879")?;
    println!("server: bound to {}", server_socket.local_addr()?);

    let (ready_tx, ready_rx) = mpsc::channel();

    let server_handle = thread::spawn(move || -> io::Result<()> {
        ready_tx.send(()).unwrap();

        let mut buf = [0u8; 256];

        // --- RECEIVE (recv_from returns data + sender address) ---
        let (n, sender) = server_socket.recv_from(&mut buf)?;
        println!("server: received {n} bytes from {sender}: {:?}", &buf[..n]);
        let msg = String::from_utf8_lossy(&buf[..n]);
        println!("server: message = \"{msg}\"");

        // --- SEND (send_to requires explicit destination address) ---
        let response = b"pong";
        let sent = server_socket.send_to(response, sender)?;
        println!("server: sent {sent} bytes to {sender}");

        // --- CLOSE: drop closes the socket ---
        drop(server_socket);
        println!("server: socket closed");
        Ok(())
    });

    ready_rx.recv().unwrap();
    thread::sleep(Duration::from_millis(5));

    // Client: bind to any available port ("0" = OS picks)
    let client_socket = UdpSocket::bind("127.0.0.1:0")?;
    println!("client: bound to {}", client_socket.local_addr()?);

    // --- SEND ---
    let msg = b"ping";
    let sent = client_socket.send_to(msg, "127.0.0.1:17879")?;
    println!("client: sent {sent} bytes");

    // --- RECEIVE ---
    let mut buf = [0u8; 256];
    let (n, from) = client_socket.recv_from(&mut buf)?;
    println!("client: received {n} bytes from {from}: \"{}\"", String::from_utf8_lossy(&buf[..n]));

    // --- CLOSE ---
    drop(client_socket);
    println!("client: socket closed");

    server_handle.join().unwrap()?;
    Ok(())
}

// ----------------------------------------------------------------
// UDP — connected (send / recv after connect)
// ----------------------------------------------------------------
//
// UdpSocket::connect() does NOT do a handshake. It just sets the default
// destination so you can use send()/recv() instead of send_to()/recv_from().
// It also filters incoming packets so only ones from that address are returned.

fn udp_connected_demo() -> io::Result<()> {
    println!("\n=== UDP (connected) ===");

    let server = UdpSocket::bind("127.0.0.1:17881")?;
    let server_addr = server.local_addr()?;
    let (ready_tx, ready_rx) = mpsc::channel();

    let server_handle = thread::spawn(move || -> io::Result<()> {
        ready_tx.send(()).unwrap();
        let mut buf = [0u8; 256];
        let (n, peer) = server.recv_from(&mut buf)?;
        let msg = String::from_utf8_lossy(&buf[..n]);
        println!("  server: \"{msg}\" from {peer}");
        server.send_to(b"ack", peer)?;
        Ok(())
    });

    ready_rx.recv().unwrap();
    thread::sleep(Duration::from_millis(5));

    let client = UdpSocket::bind("127.0.0.1:0")?;

    // connect() sets default peer — no handshake, just filters + convenience
    client.connect(server_addr)?;
    println!("  client: 'connected' to {server_addr}");

    // send() uses the address set by connect()
    client.send(b"hello connected UDP")?;
    println!("  client: sent");

    // recv() only returns packets from the connected address
    let mut buf = [0u8; 64];
    let n = client.recv(&mut buf)?;
    println!("  client: received \"{}\"", String::from_utf8_lossy(&buf[..n]));

    server_handle.join().unwrap()?;
    Ok(())
}

// ----------------------------------------------------------------
// MAIN
// ----------------------------------------------------------------

fn main() {
    tcp_demo().unwrap();
    tcp_server_loop_demo().unwrap();
    udp_unconnected_demo().unwrap();
    udp_connected_demo().unwrap();
}
