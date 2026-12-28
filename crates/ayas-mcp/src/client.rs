//! Small loopback HTTP client used by the stdio bridge.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// Posts JSON to the local MCP endpoint and returns status, normalized headers, and body.
#[allow(clippy::type_complexity)]
pub fn post_json(
    port: u16,
    host_header: &str,
    token: Option<&str>,
    body: &str,
) -> Result<(u16, Vec<(String, String)>, String), String> {
    let authorization = token
        .map(|value| format!("Authorization: Bearer {value}\r\n"))
        .unwrap_or_default();
    request(
        port,
        host_header,
        "POST",
        "/__ayas/mcp",
        &authorization,
        body,
    )
}

/// Gets JSON from a local application endpoint.
#[allow(clippy::type_complexity)]
pub fn get_json(
    port: u16,
    host_header: &str,
    path: &str,
) -> Result<(u16, Vec<(String, String)>, String), String> {
    request(port, host_header, "GET", path, "", "")
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn request(
    port: u16,
    host_header: &str,
    method: &str,
    path: &str,
    authorization: &str,
    body: &str,
) -> Result<(u16, Vec<(String, String)>, String), String> {
    let addr: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .map_err(|err: std::net::AddrParseError| err.to_string())?;
    let mut stream =
        TcpStream::connect_timeout(&addr, Duration::from_secs(1)).map_err(|err| err.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .map_err(|err| err.to_string())?;
    stream
        .set_write_timeout(Some(Duration::from_secs(1)))
        .map_err(|err| err.to_string())?;
    write!(stream, "{method} {path} HTTP/1.1\r\nHost: {host_header}\r\n{authorization}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).map_err(|err| err.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut status_line = String::new();
    reader
        .read_line(&mut status_line)
        .map_err(|err| err.to_string())?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u16>().ok())
        .ok_or("invalid HTTP status line")?;
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).map_err(|err| err.to_string())?;
        if line == "\r\n" || line.is_empty() {
            break;
        }
        let (name, value) = line
            .trim_end_matches(['\r', '\n'])
            .split_once(':')
            .ok_or("invalid HTTP header")?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    let raw = read_body(&mut reader, &headers)?;
    Ok((status, headers, String::from_utf8_lossy(&raw).into_owned()))
}

fn read_body(reader: &mut impl BufRead, headers: &[(String, String)]) -> Result<Vec<u8>, String> {
    if let Some((_, value)) = headers.iter().find(|(name, _)| name == "content-length") {
        let length = value.parse::<usize>().map_err(|err| err.to_string())?;
        let mut body = vec![0; length];
        reader
            .read_exact(&mut body)
            .map_err(|err| err.to_string())?;
        return Ok(body);
    }
    if headers
        .iter()
        .any(|(name, value)| name == "transfer-encoding" && value.eq_ignore_ascii_case("chunked"))
    {
        return read_chunked(reader);
    }
    let mut body = Vec::new();
    reader
        .read_to_end(&mut body)
        .map_err(|err| err.to_string())?;
    Ok(body)
}

fn read_chunked(reader: &mut impl BufRead) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).map_err(|err| err.to_string())?;
        let size = usize::from_str_radix(line.trim().split(';').next().unwrap_or(""), 16)
            .map_err(|err| err.to_string())?;
        if size == 0 {
            break;
        }
        let start = body.len();
        body.resize(start + size, 0);
        reader
            .read_exact(&mut body[start..])
            .map_err(|err| err.to_string())?;
        let mut ending = [0; 2];
        reader
            .read_exact(&mut ending)
            .map_err(|err| err.to_string())?;
    }
    Ok(body)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::io::{self, Read};
    use std::net::TcpListener;
    use std::thread;

    fn consume_request(stream: &mut TcpStream) -> io::Result<()> {
        let mut reader = BufReader::new(stream);
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "request headers ended early",
                ));
            }
            if line == "\r\n" {
                break;
            }
            if let Some((name, value)) = line.trim_end_matches(['\r', '\n']).split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                content_length = value
                    .trim()
                    .parse()
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            }
        }
        let mut body = vec![0; content_length];
        reader.read_exact(&mut body)
    }

    fn request_with_response(response: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
        let port = listener.local_addr().expect("address").port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            if consume_request(&mut stream).is_ok() {
                stream.write_all(response.as_bytes()).expect("response");
            }
        });
        let result = post_json(port, "127.0.0.1", None, "{}").expect("post");
        server.join().expect("server");
        result.2
    }

    #[test]
    fn gets_json_after_stub_consumes_full_request() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
        let port = listener.local_addr().expect("address").port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            consume_request(&mut stream).expect("request consumed");
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                .expect("response");
        });
        let response = get_json(port, "127.0.0.1", "/__ayas/insights").expect("get");
        server.join().expect("server");
        assert_eq!(response.0, 200);
        assert_eq!(response.2, "ok");
    }

    #[test]
    fn decodes_content_length_response() {
        assert_eq!(
            request_with_response("HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok"),
            "ok"
        );
    }

    #[test]
    fn decodes_chunked_response() {
        assert_eq!(
            request_with_response(
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n\r\n"
            ),
            "ok"
        );
    }
}
