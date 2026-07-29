use multipath_lab::server::Server;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let server = Server::bind("0.0.0.0:9000").await?;

    println!("server listening on 9000");

    loop {
        let packet = server.recv_packet().await?;

        println!("{:?}", packet);
    }
}
