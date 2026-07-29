use crate::{packet::Packet, transport::UdpTransport};

pub struct Server {
    transport: UdpTransport,
}

impl Server {
    pub async fn bind(addr: &str) -> std::io::Result<Self> {
        let transport = UdpTransport::bind(addr).await?;

        Ok(Self { transport })
    }

    pub async fn recv_packet(&self) -> std::io::Result<Packet> {
        let mut buffer = [0u8; 1024];

        let (size, _) = self.transport.receive(&mut buffer).await?;

        Packet::decode(&buffer[..size])
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid packet"))
    }

    pub async fn run(&self) -> std::io::Result<()> {
        loop {
            let packet = self.recv_packet().await?;

            println!("{:?}", packet);
        }
    }
}
