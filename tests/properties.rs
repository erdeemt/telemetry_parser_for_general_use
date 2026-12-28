use proptest::collection::vec;
use proptest::prelude::*;
use telemetry_packet::{Frame, encode, parse};

proptest! {
    // Tamamen rastgele girdi parse'a panic attırmamalı
    #[test]
    fn parse_never_panics(data in vec(any::<u8>(), 0..600)) {
        let _ = parse(&data);
    }

    // Doğru sync ile başlayan girdi, uzunluk ve CRC kontrollerine kadar ilerler
    #[test]
    fn parse_never_panics_after_sync(tail in vec(any::<u8>(), 0..600)) {
        let mut data = vec![0xAA, 0x55];
        data.extend(tail);
        let _ = parse(&data);
    }

    // encode edilen her paket parse'tan aynı çıkmalı
    #[test]
    fn round_trip(id: u8, payload in vec(any::<u8>(), 0..=255)) {
        let mut out = [0u8; 261];
        let n = encode(id, &payload, &mut out).unwrap();
        prop_assert_eq!(parse(&out[..n]), Ok(Frame { id, payload: &payload }));
    }

    // Payload veya CRC'de tek bit bozulursa paket kabul edilmemeli
    #[test]
    fn single_bit_flip_is_rejected(
        id: u8,
        payload in vec(any::<u8>(), 0..=255),
        pos: prop::sample::Index,
        bit in 0..8u8,
    ) {
        let mut out = [0u8; 261];
        let n = encode(id, &payload, &mut out).unwrap();
        let i = 4 + pos.index(n - 4);
        out[i] ^= 1 << bit;
        prop_assert!(parse(&out[..n]).is_err());
    }
}
