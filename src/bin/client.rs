use multipath_lab::packet::Packet;

use tokio::{
    net::UdpSocket,
    time::{Duration, sleep},
};

#[tokio::main]
async fn main() {
    let socket = UdpSocket::bind("0.0.0.0:0").await.unwrap();

    let mut sequence = 0;

    loop {
        let packet = Packet {
            sequence,
            payload: b"hello".to_vec(),
        };

        println!("{:?}", packet);

        let data = packet.encode();

        socket.send_to(&data, "127.0.0.1:9000").await.unwrap();

        println!("sent packet {}", sequence);

        sequence += 1;

        sleep(Duration::from_secs(1)).await;
    }
}
