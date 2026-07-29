use multipath_lab::transport::UdpTransport;

#[tokio::test]
async fn udp_transport_send_receive() {
    let receiver = UdpTransport::bind("127.0.0.1:0").await.unwrap();

    let sender = UdpTransport::bind("127.0.0.1:0").await.unwrap();

    let target = receiver.local_addr().unwrap();

    let data = b"hello";

    sender.send(data, target).await.unwrap();

    let mut buffer = [0u8; 1024];

    let (size, _) = receiver.receive(&mut buffer).await.unwrap();

    assert_eq!(&buffer[..size], data);
}
