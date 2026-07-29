use std::{net::SocketAddr, time::Duration};

use tokio::time::sleep;

use multipath_lab::{client::Client, packet::Packet};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let target: SocketAddr = "127.0.0.1:9000".parse().unwrap();

    let client = Client::connect("0.0.0.0:0", target).await?;

    let mut sequence = 0;

    loop {
        let packet = Packet {
            stream_id: 0,
            sequence,
            payload: b"hello".to_vec(),
        };

        client.send(&packet).await?;

        println!("{:?}", packet);

        sequence += 1;

        sleep(Duration::from_secs(1)).await;
    }
}
