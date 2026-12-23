use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use tcp_server::{ServerConfig, TcpServer};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = ServerConfig::new(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
        5000,
    ));
    if let Err(err) = config.run().await {
        eprintln!("Server error: {err}");
        std::process::exit(1);
    }
}
