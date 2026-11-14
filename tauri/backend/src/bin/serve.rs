//! The backend over HTTP, with no window: for work on the frontend in a
//! browser, and for driving the app's command path from a test or a script.
//!
//! ```text
//! cargo run --release -p drosophila-app-backend --bin serve [-- --port 7878]
//! ```
//!
//! It listens on this machine only. `POST /command` takes a command as JSON
//! and answers with the backend's reply. `GET /snapshot` answers with the live
//! simulation's latest snapshot as bytes, and `GET /snapshot?tick=12` with the
//! one of that tick; with nothing if there is none.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use drosophila_app_backend::{Backend, Config};

fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    // Any page on this machine may ask: the frontend's own server is on
    // another port while it is being worked on.
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: content-type\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

fn respond_bytes(stream: &mut TcpStream, body: &[u8]) {
    let status = if body.is_empty() {
        "204 No Content"
    } else {
        "200 OK"
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn serve(backend: &Backend, mut stream: TcpStream) {
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(stream) => stream,
        Err(_) => return,
    });
    let mut first = String::new();
    if reader.read_line(&mut first).is_err() {
        return;
    }
    let mut length = 0_usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut parts = first.split_whitespace();
    match (parts.next(), parts.next()) {
        (Some("OPTIONS"), _) => respond(&mut stream, "204 No Content", ""),
        (Some("GET"), Some(path)) if path.split('?').next() == Some("/snapshot") => {
            // `/snapshot` is the latest; `/snapshot?tick=12` is that tick's.
            let tick = path
                .split_once("?tick=")
                .map(|(_, tick)| tick.parse::<u64>());
            let bytes = match tick {
                None => backend.snapshot(),
                Some(Ok(tick)) => backend.snapshot_at(tick),
                Some(Err(_)) => None,
            };
            respond_bytes(&mut stream, bytes.as_deref().map_or(&[], Vec::as_slice));
        }
        (Some("POST"), Some("/command")) => {
            let mut body = vec![0; length.min(16 << 20)];
            if reader.read_exact(&mut body).is_err() {
                return respond(&mut stream, "400 Bad Request", r#"{"error":"no body"}"#);
            }
            let request = String::from_utf8_lossy(&body);
            respond(&mut stream, "200 OK", &backend.handle(&request));
        }
        _ => respond(&mut stream, "404 Not Found", r#"{"error":"POST /command"}"#),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut port = 7878_u16;
    while let Some(arg) = args.next() {
        if arg == "--port" {
            port = args
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or_else(|| {
                    eprintln!("--port needs a number");
                    std::process::exit(2);
                });
        }
    }
    let config = Config::discover();
    eprintln!("graph {}", config.graph.display());
    let backend = Backend::open(config).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|error| {
        eprintln!("port {port}: {error}");
        std::process::exit(1);
    });
    eprintln!("listening on http://127.0.0.1:{port}/command");
    for stream in listener.incoming().flatten() {
        let backend = Arc::clone(&backend);
        // A film takes seconds; other commands should not wait for it.
        std::thread::spawn(move || serve(&backend, stream));
    }
}
