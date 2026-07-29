use multipath_lab::{client::Client, packet::Packet, server::Server};

use std::net::SocketAddr;

#[tokio::test]
async fn client_can_send_packet_to_server() {
    let server = Server::bind("127.0.0.1:9001").await.unwrap();

    let target: SocketAddr = "127.0.0.1:9001".parse().unwrap();

    let client = Client::connect("127.0.0.1:0", target).await.unwrap();

    let expected = Packet {
        stream_id: 0,
        sequence: 42,
        payload: b"hello".to_vec(),
    };

    client.send(&expected).await.unwrap();

    let received = server.recv_packet().await.unwrap();

    assert_eq!(received, expected);
}

#[tokio::test]
async fn server_keeps_multiple_stream_ids() {
    let server = Server::bind("127.0.0.1:9003").await.unwrap();

    let target: SocketAddr = "127.0.0.1:9003".parse().unwrap();

    let client = Client::connect("127.0.0.1:0", target).await.unwrap();

    let packets = vec![
        Packet {
            stream_id: 1,
            sequence: 0,
            payload: b"a".to_vec(),
        },
        Packet {
            stream_id: 2,
            sequence: 0,
            payload: b"b".to_vec(),
        },
    ];

    for packet in &packets {
        client.send(packet).await.unwrap();
    }

    let received1 = server.recv_packet().await.unwrap();
    let received2 = server.recv_packet().await.unwrap();

    assert_eq!(received1, packets[0]);
    assert_eq!(received2, packets[1]);
}
