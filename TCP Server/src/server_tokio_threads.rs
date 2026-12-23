use std::{ io::{ self }, net::{ SocketAddr } };

use tokio::net::{ TcpListener, TcpStream };
use tokio::io::{ AsyncReadExt, AsyncWriteExt };
use tokio::time::{ sleep, Duration };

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

    let mut buffer = [0u8; 1024];
    let bytes_read = stream.read(&mut buffer).await?;

    if bytes_read == 0 {
        return Err(
            io::Error::new(io::ErrorKind::UnexpectedEof, "client closed before sending data")
        );
    }

    let message = String::from_utf8_lossy(&buffer[..bytes_read]);

    sleep(Duration::from_secs(5)).await;

    println!("Received: {}", message);

    stream.write_all(b"Hello from RoomSense. Have a nice day!").await?;

    println!("The client with address: {address} has disconnected!");

    Ok(())
}
