use std::io;

use tokio::{io::AsyncWriteExt, net::TcpStream};

pub struct HttpResponse {
    status_code: u16,
    reason: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

pub struct HttpResponseBuilder {
    status_code: u16,
    reason: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl HttpResponse {
    pub fn builder() -> HttpResponseBuilder {
        HttpResponseBuilder {
            status_code: 200,
            reason: "OK".to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub async fn write_to(&self, stream: &mut TcpStream) -> io::Result<()> {
        let status_line = format!("HTTP/1.1 {} {}\r\n", self.status_code, self.reason);
        stream.write_all(status_line.as_bytes()).await?;

        for (name, value) in &self.headers {
            let header_line = format!("{name}: {value}\r\n");
            stream.write_all(header_line.as_bytes()).await?;
        }

        let end_headers = format!(
            "Content-Length: {}\r\nConnection: close\r\n\r\n",
            self.body.len()
        );
        stream.write_all(end_headers.as_bytes()).await?;
        stream.write_all(&self.body).await
    }
}

impl HttpResponseBuilder {
    pub fn status(mut self, code: u16, reason: impl Into<String>) -> Self {
        self.status_code = code;
        self.reason = reason.into();
        self
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn body(mut self, body: impl AsRef<[u8]>) -> Self {
        self.body = body.as_ref().to_vec();
        self
    }

    pub fn build(self) -> HttpResponse {
        HttpResponse {
            status_code: self.status_code,
            reason: self.reason,
            headers: self.headers,
            body: self.body,
        }
    }
}