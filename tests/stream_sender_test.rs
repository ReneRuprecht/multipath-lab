use std::net::SocketAddr;

use multipath_lab::{client::Client, packet::Packet, server::Server, stream_sender::StreamSender};

#[tokio::test]
async fn stream_sender_increments_sequence() {
    let server = Server::bind("127.0.0.1:9004").await.unwrap();

    let target: SocketAddr = "127.0.0.1:9004".parse().unwrap();

    let client = Client::connect("127.0.0.1:0", target).await.unwrap();

    let mut sender = StreamSender::new(7, client);

    sender.send(b"hello".to_vec()).await.unwrap();
    sender.send(b"world".to_vec()).await.unwrap();

    let first = server.recv_packet().await.unwrap();
    let second = server.recv_packet().await.unwrap();

    assert_eq!(
        first,
        Packet {
            stream_id: 7,
            sequence: 0,
            payload: b"hello".to_vec(),
        }
    );

    assert_eq!(
        second,
        Packet {
            stream_id: 7,
            sequence: 1,
            payload: b"world".to_vec(),
        }
    );
}
