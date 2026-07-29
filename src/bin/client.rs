use std::net::SocketAddr;

use multipath_lab::client::Client;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let target: SocketAddr = "127.0.0.1:9000".parse().unwrap();

    let client = Client::connect("0.0.0.0:0", target).await?;

    client.run().await
}
