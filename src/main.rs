use multipath_lab::{packet::Packet, transport::UdpTransport};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let transport = UdpTransport::bind("0.0.0.0:9000").await?;

    println!("server listening on 9000");

    let mut buffer = [0u8; 1024];

    loop {
        let (size, addr) = transport.receive(&mut buffer).await?;

        println!("received {} bytes from {}", size, addr);

        if let Some(packet) = Packet::decode(&buffer[..size]) {
            println!("{:?}", packet);
        }
    }
}
