//! SSE wire-level checks for the todo CLI smoke scenario.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// Confirms a todo create broadcasts a `todo` event to an open SSE connection.
pub fn verify(addr: SocketAddr) -> Result<(), String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    write!(
        stream,
        "GET /api/todos/events HTTP/1.1\r\nHost: {addr}\r\n\r\n"
    )
    .map_err(|error| error.to_string())?;
    let mut response = Vec::new();
    let mut chunk = [0_u8; 1024];
    loop {
        let count = stream
            .read(&mut chunk)
            .map_err(|error| format!("SSE read: {error}"))?;
        response.extend_from_slice(&chunk[..count]);
        if String::from_utf8_lossy(&response).contains("\r\n\r\n") {
            break;
        }
    }
    let head = String::from_utf8_lossy(&response);
    if !head.starts_with("HTTP/1.1 200") || !head.to_ascii_lowercase().contains("text/event-stream")
    {
        return Err(format!("SSE response invalid: {head}"));
    }
    post_todo(addr)?;
    read_event(&mut stream, &mut response, &mut chunk)
}

fn post_todo(addr: SocketAddr) -> Result<(), String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|error| error.to_string())?;
    let body = r#"{"title":"SSE task"}"#;
    write!(stream, "POST /api/todos HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len())
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn read_event(
    stream: &mut TcpStream,
    response: &mut Vec<u8>,
    chunk: &mut [u8],
) -> Result<(), String> {
    while !String::from_utf8_lossy(response).contains("event: todo")
        || !String::from_utf8_lossy(response).contains("SSE task")
    {
        let count = stream
            .read(chunk)
            .map_err(|error| format!("SSE event read: {error}"))?;
        response.extend_from_slice(&chunk[..count]);
        if response.len() > 32_768 {
            return Err("SSE event exceeded read limit".to_owned());
        }
    }
    Ok(())
}
