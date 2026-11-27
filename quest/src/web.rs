//! A tiny HTTP server for the browser UI, built on `std::net` only.
//!
//! Security, since this server can trigger compiling and running code:
//! - it binds to 127.0.0.1 only, so nothing else on the network can reach it;
//! - it rejects requests whose Host header isn't its own address (DNS rebinding);
//! - every state-changing request must be a POST carrying a per-run token that
//!   only the served page knows (no CORS headers, so other sites can't read it);
//! - there is no endpoint that writes source files.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use colored::Colorize;
use serde_json::json;

use crate::engine::{self, Game, Shared};
use crate::warmup;

const PAGE: &str = include_str!("../assets/index.html");
const TOKEN_PLACEHOLDER: &str = "__QUEST_TOKEN__";
const FIRST_PORT: u16 = 7878; // the port from the Rust book's web server chapter
const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 4 * 1024;

struct Server {
    game: Shared,
    allowed_hosts: [String; 2],
    token: String,
    page: String,
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

pub fn serve(root: &Path, open_browser: bool) -> crate::Result<ExitCode> {
    let game: Shared = Arc::new(Mutex::new(Game::new(root)?));
    let listener = bind()?;
    let port = listener.local_addr()?.port();
    let token = make_token();
    let server = Arc::new(Server {
        game: Arc::clone(&game),
        allowed_hosts: [format!("127.0.0.1:{port}"), format!("localhost:{port}")],
        page: PAGE.replace(TOKEN_PLACEHOLDER, &token),
        token,
    });

    thread::spawn(move || engine::run_checker(game));

    let url = format!("http://127.0.0.1:{port}/");
    println!(
        "{} {}",
        "🦀 Rust Quest is running at".bold(),
        url.cyan().underline()
    );
    println!(
        "{}",
        "Edit the exercises in your editor; the game updates when you save. Press Ctrl+C to stop."
            .dimmed()
    );
    if open_browser {
        open_in_browser(&url);
    }

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let server = Arc::clone(&server);
        thread::spawn(move || {
            let _ = handle(stream, &server);
        });
    }
    Ok(ExitCode::SUCCESS)
}

fn bind() -> crate::Result<TcpListener> {
    for port in FIRST_PORT..FIRST_PORT + 20 {
        if let Ok(listener) = TcpListener::bind(("127.0.0.1", port)) {
            return Ok(listener);
        }
    }
    Err(format!(
        "ports {FIRST_PORT}-{} are all busy. Is another Rust Quest already running?",
        FIRST_PORT + 19
    )
    .into())
}

/// A random-enough secret for this run. `RandomState` is seeded from the OS.
fn make_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    (0..2u32)
        .map(|i| {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_u128(nanos);
            hasher.write_u32(std::process::id());
            hasher.write_u32(i);
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

fn open_in_browser(url: &str) {
    #[cfg(windows)]
    let result = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = Command::new("xdg-open").arg(url).spawn();
    if result.is_err() {
        println!("Open {url} in your browser.");
    }
}

fn handle(mut stream: TcpStream, server: &Server) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let Some(request) = read_request(&mut stream)? else {
        return Ok(());
    };

    let host_ok = request
        .header("host")
        .is_some_and(|host| server.allowed_hosts.iter().any(|allowed| allowed == host));
    if !host_ok {
        return respond(
            &mut stream,
            "403 Forbidden",
            "text/plain",
            b"forbidden host",
        );
    }

    let path = request.path.split('?').next().unwrap_or("/");
    match (request.method.as_str(), path) {
        ("GET", "/") => respond(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            server.page.as_bytes(),
        ),
        ("GET", "/api/state") => {
            let snapshot = server.game.lock().expect("game lock").snapshot();
            let body = serde_json::to_vec(&snapshot).unwrap_or_default();
            respond(&mut stream, "200 OK", "application/json", &body)
        }
        ("GET", "/api/version") => {
            let version = server.game.lock().expect("game lock").version();
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                version.to_string().as_bytes(),
            )
        }
        ("POST", action) if action.starts_with("/api/") => {
            if request.header("x-quest-token") != Some(server.token.as_str()) {
                return respond(&mut stream, "403 Forbidden", "text/plain", b"bad token");
            }
            if action == "/api/warmup" {
                return match answer_warmup(server, &request.body) {
                    Ok(value) => respond(
                        &mut stream,
                        "200 OK",
                        "application/json",
                        value.to_string().as_bytes(),
                    ),
                    Err(message) => respond(
                        &mut stream,
                        "400 Bad Request",
                        "application/json",
                        json!({ "error": message }).to_string().as_bytes(),
                    ),
                };
            }
            let argument = request.body.trim();
            let mut game = server.game.lock().expect("game lock");
            let result = match action {
                "/api/focus" => game.set_focus(argument).map(|()| json!({})),
                "/api/check" => {
                    game.request_check();
                    Ok(json!({}))
                }
                "/api/hint" => game.hint(argument).map(|hint| json!({ "hint": hint })),
                "/api/name" => game.set_name(argument).map(|()| json!({})),
                _ => Err("unknown action".to_string()),
            };
            drop(game);
            match result {
                Ok(value) => respond(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    value.to_string().as_bytes(),
                ),
                Err(message) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    json!({ "error": message }).to_string().as_bytes(),
                ),
            }
        }
        _ => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

/// `{"exercise": "basics1", "index": 0, "choice": 2}` for predict/hypothesis,
/// `{"exercise": "basics3", "index": 0, "order": [3, 0, 1, 2]}` for arrange.
fn answer_warmup(server: &Server, body: &str) -> Result<serde_json::Value, String> {
    let body: serde_json::Value =
        serde_json::from_str(body).map_err(|_| "invalid request".to_string())?;
    let name = body["exercise"].as_str().ok_or("missing exercise")?;
    let index = body["index"].as_u64().ok_or("missing index")? as usize;

    if let Some(choice) = body["choice"].as_u64() {
        let feedback =
            server
                .game
                .lock()
                .expect("game lock")
                .answer_choice(name, index, choice as usize)?;
        return serde_json::to_value(feedback).map_err(|e| e.to_string());
    }

    let order: Vec<usize> = body["order"]
        .as_array()
        .ok_or("missing order")?
        .iter()
        .map(|v| v.as_u64().map(|n| n as usize))
        .collect::<Option<_>>()
        .ok_or("invalid order")?;
    let job = server
        .game
        .lock()
        .expect("game lock")
        .arrange_job(name, index, &order)?;
    // Compile without holding the lock: this takes a few seconds. The first time,
    // the solution is compiled too, on a second thread at the same time.
    let (attempt, expected) = std::thread::scope(|scope| {
        let solution = job.expected.is_none().then(|| {
            scope.spawn(|| warmup::outcome(&job.root, &job.solution).map_err(|e| e.to_string()))
        });
        let attempt = warmup::outcome(&job.root, &job.attempt).map_err(|e| e.to_string());
        let expected = match (solution, &job.expected) {
            (Some(handle), _) => handle
                .join()
                .unwrap_or_else(|_| Err("compiler thread crashed".to_string())),
            (None, Some(cached)) => Ok(cached.clone()),
            (None, None) => Err("no solution output".to_string()),
        };
        (attempt, expected)
    });
    let (attempt, expected) = (attempt?, expected?);
    if job.expected.is_none() {
        server
            .game
            .lock()
            .expect("game lock")
            .remember_solution_outcome(name, index, expected.clone());
    }
    let correct = attempt == expected && expected.starts_with("Prints:");
    let feedback = server
        .game
        .lock()
        .expect("game lock")
        .finish_arrange(name, index, attempt, correct)?;
    serde_json::to_value(feedback).map_err(|e| e.to_string())
}

fn read_request(stream: &mut TcpStream) -> io::Result<Option<Request>> {
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(position) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break position;
        }
        if buffer.len() > MAX_HEADER_BYTES {
            return Ok(None);
        }
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Ok(None);
        }
        buffer.extend_from_slice(&chunk[..read]);
    };

    let head = String::from_utf8_lossy(&buffer[..header_end]).into_owned();
    let mut lines = head.split("\r\n");
    let Some(request_line) = lines.next() else {
        return Ok(None);
    };
    let mut parts = request_line.split_whitespace();
    let (Some(method), Some(path)) = (parts.next(), parts.next()) else {
        return Ok(None);
    };
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();

    let content_length: usize = headers
        .iter()
        .find(|(key, _)| key == "content-length")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(0);
    if content_length > MAX_BODY_BYTES {
        return Ok(None);
    }
    let mut body = buffer[header_end + 4..].to_vec();
    while body.len() < content_length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..read]);
    }
    body.truncate(content_length);

    Ok(Some(Request {
        method: method.to_string(),
        path: path.to_string(),
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    }))
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\n\
         Referrer-Policy: no-referrer\r\n\
         Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; connect-src 'self'; frame-ancestors 'none'\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_and_differ() {
        let a = make_token();
        let b = make_token();
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }

    #[test]
    fn page_has_a_token_placeholder() {
        assert!(PAGE.contains(TOKEN_PLACEHOLDER));
    }
}
