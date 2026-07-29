use multipath_lab::packet::Packet;
use tokio::net::UdpSocket;

#[tokio::main]
async fn main() {
    let socket = UdpSocket::bind("0.0.0.0:9000").await.unwrap();

    println!("server listening on 9000");

    let mut buffer = [0u8; 1024];

    loop {
        let (size, addr) = socket.recv_from(&mut buffer).await.unwrap();

        match Packet::decode(&buffer[..size]) {
            Some(packet) => {
                println!(
                    "from {} sequence={} payload={:?}",
                    addr, packet.sequence, packet.payload
                );
            }

            None => {
                println!("invalid packet from {}", addr);
            }
        }
    }
}
