use crate::{client::Client, packet::Packet};

pub struct StreamSender {
    stream_id: u32,
    sequence: u64,
    client: Client,
}

impl StreamSender {
    pub fn new(stream_id: u32, client: Client) -> Self {
        Self {
            stream_id,
            sequence: 0,
            client,
        }
    }
    pub async fn send(&mut self, payload: Vec<u8>) -> std::io::Result<()> {
        let packet = Packet {
            stream_id: self.stream_id,
            sequence: self.sequence,
            payload,
        };

        self.client.send(&packet).await?;

        self.sequence += 1;

        Ok(())
    }
}
