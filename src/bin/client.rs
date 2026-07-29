use multipath_lab::{packet::Packet, transport::UdpTransport};

use std::net::SocketAddr;
use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let transport = UdpTransport::bind("0.0.0.0:0").await?;

    let target: SocketAddr = "127.0.0.1:9000".parse().unwrap();

    let mut sequence = 0;

    loop {
        let packet = Packet {
            sequence,
            payload: b"hello".to_vec(),
        };

        let data = packet.encode();

        transport.send(&data, target).await?;

        println!("sent packet {}", sequence);

        sequence += 1;

        sleep(Duration::from_secs(1)).await;
    }
}
