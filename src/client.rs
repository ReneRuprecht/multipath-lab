use std::{net::SocketAddr, time::Duration};

use tokio::time::sleep;

use crate::{packet::Packet, transport::UdpTransport};

pub struct Client {
    transport: UdpTransport,
    target: SocketAddr,
}

impl Client {
    pub async fn connect(local_addr: &str, target: SocketAddr) -> std::io::Result<Self> {
        let transport = UdpTransport::bind(local_addr).await?;

        Ok(Self { transport, target })
    }

    pub async fn send(&self, packet: &Packet) -> std::io::Result<()> {
        let data = packet.encode();

        self.transport.send(&data, self.target).await?;

        Ok(())
    }

    pub async fn run(&self) -> std::io::Result<()> {
        let mut sequence = 0;

        loop {
            let packet = Packet {
                sequence,
                payload: b"hello".to_vec(),
            };

            self.send(&packet).await?;

            println!("sent packet {}", sequence);

            sequence += 1;

            sleep(Duration::from_secs(1)).await;
        }
    }
}
