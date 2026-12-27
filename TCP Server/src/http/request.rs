use std::io;

use tokio::{ io::{ AsyncBufReadExt, BufReader }, net::TcpStream };

use super::HttpMethod;

pub struct HttpRequest {
    method: HttpMethod,
    path: String,
    version: String,
    headers: Vec<(String, String)>,
}

impl HttpRequest {
    pub fn path(&self) -> &str {
        &self.path
    }
}

pub trait Request {
    async fn read_from(reader: &mut BufReader<TcpStream>) -> std::io::Result<Self>
        where Self: Sized;
}

impl Request for HttpRequest {
    async fn read_from(reader: &mut BufReader<TcpStream>) -> std::io::Result<Self> {
        let mut lines = reader.lines();

        let request_lines = lines
            .next_line().await?
            .ok_or_else(|| invalid_data("missing request line"))?;

        let (method, path, version) = parse_request_line(&request_lines)?;

        let mut headers = Vec::new();
        let mut found_end_of_headers = false;

        while let Some(line) = lines.next_line().await? {
            if line.is_empty() {
                found_end_of_headers = true;
                break;
            }

            headers.push(parse_header_line(&line)?);
        }

        if !found_end_of_headers {
            return Err(
                io::Error::new(io::ErrorKind::UnexpectedEof, "headers ended before the blank line")
            );
        }

        Ok(Self {
            method,
            path,
            version,
            headers,
        })
    }
}

fn parse_header_line(line: &str) -> io::Result<(String, String)> {
    let (name, value) = line.split_once(':').ok_or_else(|| invalid_data("header is missing ':'"))?;

    let name = name.trim();
    if name.is_empty() {
        return Err(invalid_data("header name is empty"));
    }

    Ok((name.to_owned(), value.trim().to_owned()))
}

fn parse_request_line(line: &str) -> io::Result<(HttpMethod, String, String)> {
    let mut parts = line.split_whitespace();

    let method = parts
        .next()
        .ok_or_else(|| invalid_data("missing HTTP method"))?
        .parse::<HttpMethod>()
        .map_err(|_| invalid_data("invalid HTTP method"))?;

    let path = parts
        .next()
        .ok_or_else(|| invalid_data("missing request target"))?
        .to_owned();

    let version = parts
        .next()
        .ok_or_else(|| invalid_data("missing HTTP version"))?
        .to_owned();

    if parts.next().is_some() {
        return Err(invalid_data("too many parts in request line"));
    }

    if !version.starts_with("HTTP/") {
        return Err(invalid_data("invalid HTTP version"));
    }

    Ok((method, path, version))
}

fn invalid_data(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
