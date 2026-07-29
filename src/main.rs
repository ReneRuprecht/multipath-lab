use tokio::net::UdpSocket;


#[tokio::main]
async fn main() {

    let socket =
        UdpSocket::bind("0.0.0.0:9000")
            .await
            .unwrap();

    println!("server listening on 9000");


    let mut buffer = [0u8; 1024];


    loop {

        let (size, addr) =
            socket
                .recv_from(&mut buffer)
                .await
                .unwrap();


        let message =
            String::from_utf8_lossy(
                &buffer[..size]
            );


        println!(
            "received from {}: {}",
            addr,
            message
        );
    }
}
