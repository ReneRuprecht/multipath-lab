use multipath_lab::packet::Packet;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_roundtrip() {
        let original = Packet {
            stream_id: 0,
            sequence: 42,
            payload: b"hello".to_vec(),
        };

        let encoded = original.encode();

        let decoded = Packet::decode(&encoded).unwrap();

        assert_eq!(decoded.sequence, original.sequence);
        assert_eq!(decoded.payload, original.payload);
    }

    #[test]
    fn empty_payload_roundtrip() {
        let original = Packet {
            stream_id: 0,
            sequence: 1,
            payload: vec![],
        };

        let encoded = original.encode();
        let decoded = Packet::decode(&encoded).unwrap();

        assert_eq!(decoded.sequence, 1);
        assert!(decoded.payload.is_empty());
    }

    #[test]
    fn large_payload_roundtrip() {
        let original = Packet {
            stream_id: 0,
            sequence: 123,
            payload: vec![42; 10000],
        };

        let encoded = original.encode();
        let decoded = Packet::decode(&encoded).unwrap();

        assert_eq!(decoded.sequence, 123);
        assert_eq!(decoded.payload.len(), 10000);
    }

    #[test]
    fn decode_rejects_short_packet() {
        let data = vec![1, 2, 3];

        let result = Packet::decode(&data);

        assert!(result.is_none());
    }
}
