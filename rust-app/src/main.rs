use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn data_dir() -> String {
    std::env::var("DATA_DIR").unwrap_or_else(|_| "/data".into())
}

fn shared_path() -> std::path::PathBuf {
    std::path::PathBuf::from(data_dir()).join("exchange.txt")
}

fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let addr = format!("0.0.0.0:{}", port);
    let _ = fs::create_dir_all(data_dir());

    let listener = TcpListener::bind(&addr).expect("bind");
    for stream in listener.incoming().flatten() {
        handle(stream);
    }
}

fn handle(mut stream: TcpStream) {
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(0) | Err(_) => return,
        Ok(n) => n,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first = req.lines().next().unwrap_or("");

    let (status, body): (&str, Vec<u8>) = if first.starts_with("GET /health") {
        ("200 OK", b"ok".to_vec())
    } else if first.starts_with("GET /data") {
        match fs::read_to_string(shared_path()) {
            Ok(s) => ("200 OK", s.into_bytes()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => ("200 OK", b"(empty)".to_vec()),
            Err(_) => ("200 OK", b"(read error)".to_vec()),
        }
    } else if first.starts_with("POST /write") {
        let body_start = req.find("\r\n\r\n").map(|i| i + 4).unwrap_or(req.len());
        let payload = req[body_start..].trim_end_matches('\0');
        let line = format!("[rust] {}\n", payload);
        let dir = data_dir();
        let _ = fs::create_dir_all(&dir);
        let ok = OpenOptions::new()
            .create(true)
            .append(true)
            .open(shared_path())
            .and_then(|mut f| f.write_all(line.as_bytes()))
            .is_ok();
        if ok {
            ("200 OK", b"written".to_vec())
        } else {
            ("500 Internal Server Error", b"write error".to_vec())
        }
    } else if first.starts_with("GET ") {
        (
            "200 OK",
            b"rust — /health, /data, POST /write".to_vec(),
        )
    } else {
        ("404 Not Found", b"not found".to_vec())
    };

    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status,
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.write_all(&body);
}
