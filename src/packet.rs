#[derive(Debug, PartialEq)]
pub struct Packet {
    pub sequence: u64,
    pub payload: Vec<u8>,
}

impl Packet {
    pub fn encode(&self) -> Vec<u8> {
        let mut data = Vec::new();

        data.extend(self.sequence.to_be_bytes());

        data.extend(&self.payload);

        data
    }

    pub fn decode(data: &[u8]) -> Option<Self> {
        if data.len() < 8 {
            return None;
        }

        let sequence = u64::from_be_bytes(data[0..8].try_into().ok()?);

        let payload = data[8..].to_vec();

        Some(Self { sequence, payload })
    }
}
