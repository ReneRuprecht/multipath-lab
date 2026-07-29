use multipath_lab::{client::Client, packet::Packet, server::Server};

use std::net::SocketAddr;

#[tokio::test]
async fn client_can_send_packet_to_server() {
    let server = Server::bind("127.0.0.1:9001").await.unwrap();

    let target: SocketAddr = "127.0.0.1:9001".parse().unwrap();

    let client = Client::connect("127.0.0.1:0", target).await.unwrap();

    let expected = Packet {
        sequence: 42,
        payload: b"hello".to_vec(),
    };

    client.send(&expected).await.unwrap();

    let received = server.recv_packet().await.unwrap();

    assert_eq!(received, expected);
}
