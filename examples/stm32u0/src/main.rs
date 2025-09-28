#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::i2c::I2c;
use embassy_time::Timer;
use tiny_code_reader::decode_qr;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_stm32::init(Default::default());
    let scl = p.PB8;
    let sda = p.PB9;
    let i2c = I2c::new_blocking(p.I2C1, scl, sda, Default::default());

    let mut tcr = tiny_code_reader::TinyCodeReader::new(i2c);
    let mut buf = [0u8; 256];

    loop {
        if tcr.read_data(&mut buf).is_ok() {
            if let Ok(qr_code) = decode_qr(&buf) {
                info!("Found QR code: {}", qr_code);
            }
        }
        Timer::after_millis(500).await;
    }
}
