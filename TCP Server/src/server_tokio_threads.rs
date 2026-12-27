use std::{ io::{ self }, net::SocketAddr };

use tokio::{ io::BufReader, net::{ TcpListener, TcpStream } };
use tokio::io::{ AsyncReadExt, AsyncWriteExt };
use tokio::time::{ sleep, Duration };

use crate::http::{ HttpRequest, HttpResponse, Request };

pub struct ServerConfig {
    addr: SocketAddr,
}

impl ServerConfig {
    pub fn new(address: SocketAddr) -> Self {
        Self { addr: address }
    }
}

pub trait TcpServer {
    fn run(&self) -> impl std::future::Future<Output = io::Result<()>> + Send;
}

impl TcpServer for ServerConfig {
    async fn run(&self) -> io::Result<()> {
        let listener = TcpListener::bind(self.addr).await?;
        println!("Listening on {}", listener.local_addr()?);

        loop {
            match listener.accept().await {
                Ok((stream, address)) => {
                    tokio::spawn(async move {
                        if let Err(err) = handle_client(stream, address).await {
                            eprintln!("Client {address} error: {err}");
                        }
                    });
                }
                Err(err) => eprintln!("Failed to accept connection: {err}"),
            }
        }
    }
}

async fn handle_client(mut stream: TcpStream, address: SocketAddr) -> io::Result<()> {
    println!("We have a new client with address: {address}");

    let mut reader = BufReader::new(stream);
    let request = HttpRequest::read_from(&mut reader).await?;

    let (status, reason, body) = match request.path() {
        "/" => (200, "OK", "Hello from RoomSense!"),
        _ => (404, "Not Found", "Page not found"),
    };

    sleep(Duration::from_secs(5)).await;

    let response = HttpResponse::builder()
        .status(status, reason)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(body)
        .build();


    response.write_to(reader.get_mut()).await?;

    println!("The client with address: {address} has disconnected!");

    Ok(())
}
