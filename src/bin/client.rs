use tokio::{
    net::UdpSocket,
    time::{sleep, Duration},
};


#[tokio::main]
async fn main() {

    let socket =
        UdpSocket::bind(
            "0.0.0.0:0"
        )
        .await
        .unwrap();


    let mut counter = 0;


    loop {

        let message =
            format!(
                "hello {}",
                counter
            );


        socket
            .send_to(
                message.as_bytes(),
                "127.0.0.1:9000"
            )
            .await
            .unwrap();


        println!(
            "sent {}",
            counter
        );


        counter += 1;


        sleep(
            Duration::from_secs(1)
        )
        .await;
    }
}
