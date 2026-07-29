use crate::{packet::Packet, transport::UdpTransport};

pub struct Server {
    transport: UdpTransport,
}

impl Server {
    pub async fn bind(addr: &str) -> std::io::Result<Self> {
        let transport = UdpTransport::bind(addr).await?;

        Ok(Self { transport })
    }

    pub async fn run(&self) -> std::io::Result<()> {
        let mut buffer = [0u8; 1024];

        loop {
            let (size, addr) = self.transport.receive(&mut buffer).await?;

            println!("received {} bytes from {}", size, addr);

            if let Some(packet) = Packet::decode(&buffer[..size]) {
                println!("{:?}", packet);
            }
        }
    }
}
