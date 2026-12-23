use std::{
    io::{ self, Read, Write },
    net::{ SocketAddr, TcpListener, TcpStream },
    thread::{ self, sleep },
    time::Duration,
};

pub struct ServerConfig {
    addr: SocketAddr,
}

impl ServerConfig {
    pub fn new(address: SocketAddr) -> Self {
        Self { addr: address }
    }
}

pub trait TcpServer {
    fn run(&self) -> io::Result<()>;
}

impl TcpServer for ServerConfig {
    fn run(&self) -> io::Result<()> {
        let listener = TcpListener::bind(self.addr)?;
        println!("Listening on {}", listener.local_addr()?);

        for connection in listener.incoming() {
            match connection {
                Ok(stream) => {
                    thread::spawn(move || handle_client(stream));
                }
                Err(err) => eprintln!("Failed to accept connection: {err}"),
            }
        }

        Ok(())
    }
}

fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    let address = match stream.peer_addr() {
        Ok(address) => address,
        Err(err) => {
            eprintln!("Could not get client address: {err}");
            return  Err(err);
        }
    };

    println!("We have a new client with address: {address}");

    let mut buffer = [0u8; 1024];
    let bytes_read = stream.read(&mut buffer)?;
    let message = String::from_utf8_lossy(&buffer[..bytes_read]);

    sleep(Duration::from_secs(5));

    println!("Received: {}", message);

    if let Err(error) = stream.write_all(b"Hello from RoomSense. Have a nice day!") {
        eprintln!("Failed to send response to {address}: {error}");
    }

    println!("The client with address: {address} has disconnected!");
    Ok(())
}
