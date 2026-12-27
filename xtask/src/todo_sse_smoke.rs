//! SSE wire-level checks for the todo CLI smoke scenario.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

const READ_DEADLINE: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_millis(200);
const MAX_RESPONSE: usize = 32_768;

/// Confirms a todo create broadcasts a `todo` event to an open SSE connection.
pub fn verify(addr: SocketAddr) -> Result<(), String> {
    let mut stream = connect(addr)?;
    write!(
        stream,
        "GET /api/todos/events HTTP/1.1\r\nHost: {addr}\r\n\r\n"
    )
    .map_err(|error| error.to_string())?;
    let response = read_headers(&mut stream)?;
    validate_sse_headers(&response)?;
    post_todo(addr)?;
    read_event(&mut stream, response)
}

fn connect(addr: SocketAddr) -> Result<TcpStream, String> {
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|error| error.to_string())?;
    Ok(stream)
}

fn read_headers(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let deadline = Instant::now() + READ_DEADLINE;
    let mut response = Vec::new();
    let mut chunk = [0_u8; 1024];
    while !String::from_utf8_lossy(&response).contains("\r\n\r\n") {
        if Instant::now() >= deadline {
            return Err("timed out waiting for HTTP headers".to_owned());
        }
        if let Some(count) = read_available(stream, &mut chunk)? {
            response.extend_from_slice(&chunk[..count]);
            check_size(response.len())?;
        }
    }
    Ok(response)
}

fn validate_sse_headers(response: &[u8]) -> Result<(), String> {
    let head = String::from_utf8_lossy(response);
    if head.starts_with("HTTP/1.1 200") && head.to_ascii_lowercase().contains("text/event-stream") {
        Ok(())
    } else {
        Err(format!("SSE response invalid: {head}"))
    }
}

fn post_todo(addr: SocketAddr) -> Result<(), String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|error| error.to_string())?;
    let body = r#"{"title":"SSE task"}"#;
    write!(stream, "POST /api/todos HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len())
        .map_err(|error| error.to_string())?;
    let response = read_headers(&mut stream)?;
    let status = String::from_utf8_lossy(&response)
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok());
    if status == Some(201) {
        Ok(())
    } else {
        Err(format!("SSE trigger POST returned {status:?}"))
    }
}

fn read_event(stream: &mut TcpStream, mut response: Vec<u8>) -> Result<(), String> {
    let deadline = Instant::now() + READ_DEADLINE;
    let mut chunk = [0_u8; 1024];
    while !has_todo_event(&response) {
        if Instant::now() >= deadline {
            return Err("timed out waiting for todo SSE event".to_owned());
        }
        if let Some(count) = read_available(stream, &mut chunk)? {
            response.extend_from_slice(&chunk[..count]);
            check_size(response.len())?;
        }
    }
    Ok(())
}

fn read_available(stream: &mut TcpStream, chunk: &mut [u8]) -> Result<Option<usize>, String> {
    match stream.read(chunk) {
        Ok(0) => Err("connection closed before response completed".to_owned()),
        Ok(count) => Ok(Some(count)),
        Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            thread::sleep(Duration::from_millis(20));
            Ok(None)
        }
        Err(error) => Err(error.to_string()),
    }
}

fn has_todo_event(response: &[u8]) -> bool {
    let text = String::from_utf8_lossy(response);
    text.contains("event: todo") && text.contains("SSE task")
}

fn check_size(size: usize) -> Result<(), String> {
    if size > MAX_RESPONSE {
        Err("SSE response exceeded read limit".to_owned())
    } else {
        Ok(())
    }
}
