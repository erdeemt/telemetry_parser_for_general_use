#![no_std]

// Paket: AA 55 | id (1) | len (1) | payload (len) | crc16 (2, big-endian)
// CRC; id, len ve payload üzerinden hesaplanır.

#[derive(Debug, PartialEq)]
pub struct Frame<'a> {
    pub id: u8,
    pub payload: &'a [u8],
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    TooShort,
    BadSync,
    BadCrc { expected: u16, got: u16 },
}

#[derive(Debug, PartialEq)]
pub enum EncodeError {
    PayloadTooLong,
    BufferTooSmall,
}

///CRC-16/CCITT-FALSE (poly 0x1021, init 0xFFFF)
pub fn crc16(data: &[u8]) -> u16 {
    let mut sum: u16 = 0xFFFF;
    let poly: u16 = 0x1021;
    let mask: u16 = 0x8000;

    for byte in data {
        let bitstring: u16 = u16::from(*byte);
        let shifted = bitstring << 8;

        sum ^= shifted;

        for _ in 0..8 {
            if (sum & mask) != 0 {
                sum = (sum << 1) ^ poly;
            } else {
                sum <<= 1;
            }
        }
    }

    sum
}

/// Ham byte'ları doğrulayıp Frame'e çevirir.
pub fn parse(buf: &[u8]) -> Result<Frame<'_>, ParseError> {
    if buf.len() < 6 {
        return Err(ParseError::TooShort);
    }
    if buf[0] != 0xAA || buf[1] != 0x55 {
        return Err(ParseError::BadSync);
    }

    let id: u8 = buf[2];
    let len: usize = usize::from(buf[3]);
    let expected_len: usize = 6 + len;

    if buf.len() < expected_len {
        return Err(ParseError::TooShort);
    }

    let payload_data = &buf[4..(4 + len)];
    let crc_high: u16 = u16::from(buf[4 + len]);
    let crc_low: u16 = u16::from(buf[5 + len]);
    let received_crc: u16 = (crc_high << 8) | crc_low;

    let crc_data = &buf[2..(4 + len)];
    let calculated_crc: u16 = crc16(crc_data);

    if received_crc != calculated_crc {
        return Err(ParseError::BadCrc {
            expected: calculated_crc,
            got: received_crc,
        });
    }

    let frame = Frame {
        id,
        payload: payload_data,
    };
    Ok(frame)
}

/// id ve payload'dan paket oluşturup out'a yazar, yazılan byte sayısını döner.
pub fn encode(id: u8, payload: &[u8], out: &mut [u8]) -> Result<usize, EncodeError> {
    let len: u8 = match u8::try_from(payload.len()) {
        Ok(value) => value,
        Err(_) => return Err(EncodeError::PayloadTooLong),
    };

    let expected_len: usize = 6 + usize::from(len);
    if out.len() < expected_len {
        return Err(EncodeError::BufferTooSmall);
    }
    let payload_end = 4 + payload.len();

    out[0] = 0xAA;
    out[1] = 0x55;
    out[2] = id;
    out[3] = len;

    out[4..payload_end].copy_from_slice(payload);

    let crc_data = &out[2..payload_end];
    let calculated_crc: u16 = crc16(crc_data);

    let crc_bytes = calculated_crc.to_be_bytes();

    out[payload_end..expected_len].copy_from_slice(&crc_bytes);

    Ok(expected_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 1. Standart CRC doğrulaması
    #[test]
    fn crc_dogru() {
        assert_eq!(crc16(b"123456789"), 0x29B1);
    }

    // 2. Minimum uzunluktan kısa paket
    #[test]
    fn parse_too_short() {
        let data = [0xAA, 0x55];

        assert_eq!(parse(&data), Err(ParseError::TooShort));
    }

    // 3. Hatalı sync byte'ları
    #[test]
    fn parse_bad_sync() {
        let data = [0xAB, 0x55, 0x01, 0x00, 0x00, 0x00];

        assert_eq!(parse(&data), Err(ParseError::BadSync));
    }

    // 4. LEN alanına göre eksik paket
    #[test]
    fn parse_incomplete_payload() {
        let data = [0xAA, 0x55, 0x01, 0x05, 0xA2, 0xB4];

        assert_eq!(parse(&data), Err(ParseError::TooShort));
    }

    // 5. Hatalı CRC
    #[test]
    fn parse_bad_crc() {
        let mut data = [0xAA, 0x55, 0x01, 0x03, 0xA2, 0xB4, 0xC6, 0x00, 0x00];

        let expected = crc16(&data[2..7]);
        let got = expected ^ 0x0001;

        data[7..9].copy_from_slice(&got.to_be_bytes());

        assert_eq!(parse(&data), Err(ParseError::BadCrc { expected, got }));
    }

    // 6. Geçerli paket
    #[test]
    fn parse_valid_frame() {
        let mut data = [0xAA, 0x55, 0x01, 0x03, 0xA2, 0xB4, 0xC6, 0x00, 0x00];

        let crc = crc16(&data[2..7]);

        data[7..9].copy_from_slice(&crc.to_be_bytes());

        assert_eq!(
            parse(&data),
            Ok(Frame {
                id: 0x01,
                payload: &[0xA2, 0xB4, 0xC6],
            })
        );
    }

    // 7. Boş payload içeren geçerli paket
    #[test]
    fn parse_empty_payload() {
        let mut data = [0xAA, 0x55, 0x01, 0x00, 0x00, 0x00];

        let crc = crc16(&data[2..4]);

        data[4..6].copy_from_slice(&crc.to_be_bytes());

        assert_eq!(
            parse(&data),
            Ok(Frame {
                id: 0x01,
                payload: &[],
            })
        );
    }

    // 8. encode edilen paket parse'tan aynı çıkmalı
    #[test]
    fn encode_then_parse() {
        let mut out = [0u8; 32];
        let n = encode(0x07, &[0x10, 0x20, 0x30], &mut out).unwrap();

        assert_eq!(n, 9);
        assert_eq!(
            parse(&out[..n]),
            Ok(Frame {
                id: 0x07,
                payload: &[0x10, 0x20, 0x30],
            })
        );
    }

    // 9. Boş payload, tam yetecek boyutta buffer
    #[test]
    fn encode_empty_payload() {
        let mut out = [0u8; 6];

        assert_eq!(encode(0x01, &[], &mut out), Ok(6));
        assert_eq!(
            parse(&out),
            Ok(Frame {
                id: 0x01,
                payload: &[],
            })
        );
    }

    // 10. İzin verilen en uzun payload
    #[test]
    fn encode_max_payload() {
        let payload = [0x5A; 255];
        let mut out = [0u8; 261];

        assert_eq!(encode(0x01, &payload, &mut out), Ok(261));
        assert_eq!(
            parse(&out),
            Ok(Frame {
                id: 0x01,
                payload: &payload,
            })
        );
    }

    // 11. LEN alanına sığmayan payload
    #[test]
    fn encode_payload_too_long() {
        let mut out = [0u8; 300];

        assert_eq!(
            encode(0x01, &[0; 256], &mut out),
            Err(EncodeError::PayloadTooLong)
        );
    }

    // 12. Bir byte eksik buffer: hata dönmeli, buffer'a dokunmamalı
    #[test]
    fn encode_buffer_too_small() {
        let mut out = [0xEE; 8];

        assert_eq!(
            encode(0x01, &[1, 2, 3], &mut out),
            Err(EncodeError::BufferTooSmall)
        );
        assert_eq!(out, [0xEE; 8]);
    }
}
