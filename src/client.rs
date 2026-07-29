use std::net::SocketAddr;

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
}
