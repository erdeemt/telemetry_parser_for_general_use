# telemetry_packet

A small Rust library for reading telemetry packets from raw bytes. It checks the sync bytes, the length and the CRC, then gives you the packet id and the payload.

It is `no_std`, has no dependencies and never allocates. The payload you get back is a slice of your own buffer, so nothing is copied.

I'm building this while learning Rust for embedded work. It is at an early stage and the API may still change.

## Packet format

| Field | Size | Notes |
|---|---|---|
| Sync | 2 bytes | Always `AA 55` |
| Id | 1 byte | Packet type, you decide the meaning |
| Length | 1 byte | Payload size, 0 to 255 |
| Payload | 0 to 255 bytes | |
| CRC | 2 bytes | Big-endian |

The CRC is CRC-16/CCITT-FALSE (polynomial `0x1021`, initial value `0xFFFF`). It covers the id, the length and the payload.

## Usage

It isn't on crates.io yet, so add it from GitHub:

```toml
[dependencies]
telemetry_packet = { git = "https://github.com/erdeemt/telemetry_parser_for_general_use" }
```

```rust
use telemetry_packet::{crc16, parse};

fn main() {
    // id = 1, length = 2, payload = 10 20
    let mut packet = [0xAA, 0x55, 0x01, 0x02, 0x10, 0x20, 0, 0];
    let crc = crc16(&packet[2..6]);
    packet[6..].copy_from_slice(&crc.to_be_bytes());

    match parse(&packet) {
        Ok(frame) => println!("id {}: {:?}", frame.id, frame.payload),
        Err(e) => println!("bad packet: {e:?}"),
    }
}
```

`parse` expects the packet to start at the first byte of the buffer and ignores anything after its end. Finding packets in a continuous stream is on the list below.

## What's next

- [ ] Encoder: build a packet from an id and a payload
- [ ] Ring buffer for incoming bytes
- [ ] Stream parser that handles packets arriving in pieces
- [ ] Fuzz testing with random and broken input
- [ ] Sending and receiving over UART on real hardware

## License

MIT, see [LICENSE](LICENSE).
