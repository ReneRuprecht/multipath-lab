#[derive(Debug, PartialEq)]
pub struct Packet {
    pub stream_id: u32,
    pub sequence: u64,
    pub payload: Vec<u8>,
}

impl Packet {
    pub fn encode(&self) -> Vec<u8> {
        let mut data = Vec::new();

        data.extend(self.stream_id.to_be_bytes());
        data.extend(self.sequence.to_be_bytes());
        data.extend(&self.payload);

        data
    }

    pub fn decode(data: &[u8]) -> Option<Self> {
        if data.len() < 12 {
            return None;
        }

        let stream_id = u32::from_be_bytes(data[0..4].try_into().ok()?);
        let sequence = u64::from_be_bytes(data[4..12].try_into().ok()?);
        let payload = data[12..].to_vec();

        Some(Self {
            stream_id,
            sequence,
            payload,
        })
    }
}
