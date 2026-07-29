use multipath_lab::{packet::Packet, transport::UdpTransport};

#[tokio::test]
async fn packet_flow_send_receive() {
    let receiver = UdpTransport::bind("127.0.0.1:0").await.unwrap();

    let receiver_addr = receiver.local_addr().unwrap();

    let sender = UdpTransport::bind("127.0.0.1:0").await.unwrap();

    let original = Packet {
        stream_id: 0,
        sequence: 42,
        payload: b"hello".to_vec(),
    };

    let encoded = original.encode();

    sender.send(&encoded, receiver_addr).await.unwrap();

    let mut buffer = [0u8; 1024];

    let (size, _) = receiver.receive(&mut buffer).await.unwrap();

    let decoded = Packet::decode(&buffer[..size]).unwrap();

    assert_eq!(decoded, original);
}

#[tokio::test]
async fn multiple_packets_flow() {
    let receiver = UdpTransport::bind("127.0.0.1:0").await.unwrap();

    let receiver_addr = receiver.local_addr().unwrap();

    let sender = UdpTransport::bind("127.0.0.1:0").await.unwrap();

    let packets = vec![
        Packet {
            stream_id: 0,
            sequence: 0,
            payload: b"hello".to_vec(),
        },
        Packet {
            stream_id: 0,
            sequence: 1,
            payload: b"world".to_vec(),
        },
        Packet {
            stream_id: 0,
            sequence: 2,
            payload: b"test".to_vec(),
        },
    ];

    for packet in &packets {
        let data = packet.encode();

        sender.send(&data, receiver_addr).await.unwrap();
    }

    let mut buffer = [0u8; 1024];

    for expected in packets {
        let (size, _) = receiver.receive(&mut buffer).await.unwrap();

        let decoded = Packet::decode(&buffer[..size]).unwrap();

        assert_eq!(decoded, expected);
    }
}
