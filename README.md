# Tiny Code Reader driver for Rust

![docs.rs](https://img.shields.io/docsrs/tiny-code-reader)

This crate provides a driver implementation for the Tiny Code Reader from Useful Sensors.

## Installation

```bash
cargo install 
```

## Usage

```rust
use tiny_code_reader::{TinyCodeReader, decode_qr};

let mut tcr = TinyCodeReader::new(i2c);
let mut buf = [0u8; 256];

loop {
    if tcr.read_data(&mut buf).is_ok() {
        if let Ok(qr_code) = decode_qr(&buf) {
            defmt::info!("Found QR code: {}", qr_code);
        }
    }
}
```

This crate has been tested on a STM32U083RC and full example code can be found in [examples/stm32u0](./examples/stm32u0).
