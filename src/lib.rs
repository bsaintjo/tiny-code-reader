//! This crate implements an `embedded-hal` driver for the Tiny Code Reader from Useful Sensors.
#![warn(missing_docs)]
#![warn(missing_debug_implementations)]
#![no_std]

#[cfg(test)]
#[macro_use]
extern crate std;

use core::str::Utf8Error;

use embedded_hal::i2c::{Error, ErrorKind, I2c};

const I2C_ADDR: u8 = 0x0c;
const LED_ADDR: u8 = 0x01;
const LED_OFF: u8 = 0x00;
const LED_ON: u8 = 0x01;

/// Implements the driver for Tiny Code Reader from Useful Sensors
///
/// | Settings | Amount | Measurement | 
/// | -------- | ------ | ----------- |
/// | Max I2C speed | 400  | kHz |
/// | Voltage | 3.3 | V |
///
/// For more information, checkout the [developer guide](https://github.com/moonshine-ai/tiny_code_reader_docs/blob/main/README.md).
///
/// ## Usage
/// ```
/// # use embedded_hal_mock::eh1::i2c::{Mock, Transaction};
/// # use tiny_code_reader::TCRError;
/// use tiny_code_reader::TinyCodeReader;
///
/// # fn main() -> Result<(), TCRError> {
/// # let expectations = [
/// # Transaction::write(0x0c, vec![0x1, 0x0]),
/// # Transaction::write(0x0c, vec![0x1, 0x1]),
/// # Transaction::read(0x0c, vec![0u8; 256])
/// # ];
/// # let mut _i2c = Mock::new(&expectations);
/// # let i2c = _i2c.clone();
/// let mut tcr = TinyCodeReader::new(i2c);
/// tcr.disable_led()?;
/// tcr.enable_led()?;
/// let mut buf = [0u8; 256];
///
/// tcr.read_data(&mut buf).unwrap();
/// # _i2c.done();
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct TinyCodeReader<I> {
    i2c: I,
}

/// Errors that can occur during Tiny Code Reader operations
#[derive(Debug, Clone)]
pub enum TCRError {
    /// Error on the I2C Bus
    I2cError(ErrorKind),
    /// Buffer must be atleast of length 2 or more
    MinBufferLength,
    /// Encountered Invalid UTF-8
    Utf8Error(Utf8Error),
}

#[cfg(feature = "defmt")]
impl defmt::Format for TCRError {
    fn format(&self, f: defmt::Formatter) {
        use defmt::Debug2Format;
        match self {
            Self::I2cError(e) => {
                defmt::write!(f, "{:?}", Debug2Format(e));
            }
            TCRError::MinBufferLength => defmt::write!(f, "Buffer must be atleast len > 2"),
            TCRError::Utf8Error(utf8_error) => defmt::write!(f, "{}", Debug2Format(utf8_error)),
        }
    }
}

impl<I> TinyCodeReader<I>
where
    I: I2c,
{
    /// Create a new driver instance of the Tiny Code Reader.
    pub fn new(i2c: I) -> Self {
        Self { i2c }
    }

    /// Enable the LED light built into the board. By default, the LED is enabled, so this is used after
    /// [`disable_led`][Self::disable_led].
    pub fn enable_led(&mut self) -> Result<(), TCRError> {
        self.i2c
            .write(I2C_ADDR, &[LED_ADDR, LED_ON])
            .map_err(|e| TCRError::I2cError(e.kind()))
    }

    /// Disable the LED light built into the board.
    pub fn disable_led(&mut self) -> Result<(), TCRError> {
        self.i2c
            .write(I2C_ADDR, &[LED_ADDR, LED_OFF])
            .map_err(|e| TCRError::I2cError(e.kind()))
    }

    /// Read QR code bytes from the sensor.
    ///
    /// The most bytes this can write to the output buffer is 256 bytes, 2 for the length and 254 for the QR code bytesmost bytes this can write
    /// to the output buffer is 256 bytes, 2 for the length and 254 for the QR code bytes.
    ///
    /// This method will return an TCRError if an I2C Bus error occurs.
    pub fn read_data(&mut self, out: &mut [u8]) -> Result<(), TCRError> {
        self.i2c
            .read(I2C_ADDR, out)
            .map_err(|e| TCRError::I2cError(e.kind()))
    }
}

/// Helper function to convert QR code bytes from Tiny Code Reader into UTF-8.
///
/// Based on the Tiny Code Reader format, the first two bytes will encode the length
///
/// # Example
/// ```
/// # use tiny_code_reader::decode_qr;
/// # use tiny_code_reader::TCRError;
/// // OK: Length is 1 and only parses up to that position.
/// assert!(matches!(decode_qr(&[0x1, 0x0, 0x48, 0xc4]), Ok("H")));
///
/// // ERR: Buffer must be atleast > 2
/// assert!(matches!(decode_qr(&[]), Err(TCRError::MinBufferLength)));
/// assert!(matches!(decode_qr(&[0x0]), Err(TCRError::MinBufferLength)));
///
/// // ERR: 0xc4 is invalid UTF8
/// assert!(matches!( decode_qr(&[0x1, 0x0, 0xc4]), Err(TCRError::Utf8Error(_))));
/// ```
pub fn decode_qr(bytes: &[u8]) -> Result<&str, TCRError> {
    if bytes.len() < 2 {
        return Err(TCRError::MinBufferLength);
    }
    let length = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    core::str::from_utf8(&bytes[2..2 + length]).map_err(TCRError::Utf8Error)
}

/// Converts QR bytes from Tiny Code Reader without validating the buffer.
///
/// # Safety
/// Will panic if the length of bytes is < 2.
///
/// # Example
/// ```
/// # use tiny_code_reader::decode_qr_unchecked;
/// assert!(matches!( unsafe { decode_qr_unchecked(&[0x1, 0x0, 0x48, 0xc4]) }, "H"));
/// ```
pub unsafe fn decode_qr_unchecked(bytes: &[u8]) -> &str {
    let length = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    unsafe { core::str::from_utf8_unchecked(&bytes[2..2 + length]) }
}

#[cfg(test)]
mod test_super {
    use super::*;

    use embedded_hal::delay::DelayNs;
    use embedded_hal_mock::eh1::{
        delay::NoopDelay,
        i2c::{Mock, Transaction},
    };

    #[test]
    fn test_mock() {
        let mut delay = NoopDelay::new();
        let expectations = [
            Transaction::write(0x0c, vec![0x1, 0x0]),
            Transaction::write(0x0c, vec![0x1, 0x1]),
            // Transaction::read(0xbb, vec![3, 4]).with_error(ErrorKind::Other),
        ];
        let mut i2c = Mock::new(&expectations);
        let mut tcr = TinyCodeReader::new(i2c.clone());
        tcr.disable_led().unwrap();
        tcr.enable_led().unwrap();

        delay.delay_ms(100);
        i2c.done();
    }

    #[test]
    fn test_mock_fail() {
        let mut delay = NoopDelay::new();
        let expectations = [
            Transaction::write(0x0c, vec![0x1, 0x0]),
            Transaction::write(0x0c, vec![0x1, 0x1]),
            // Transaction::read(0xbb, vec![3, 4]).with_error(ErrorKind::Other),
        ];
        let mut i2c = Mock::new(&expectations);
        let mut tcr = TinyCodeReader::new(i2c.clone());
        tcr.disable_led().unwrap();
        tcr.enable_led().unwrap();

        delay.delay_ms(100);
        i2c.done();
    }

    #[test]
    fn test_decode_qr() {
        assert!(matches!(decode_qr(&[]), Err(TCRError::MinBufferLength)));
        assert!(matches!(decode_qr(&[0x0]), Err(TCRError::MinBufferLength)));
        assert!(matches!(
            decode_qr(&[0x1, 0x0, 0xc4]),
            Err(TCRError::Utf8Error(_))
        ));
        assert!(matches!(decode_qr(&[0x1, 0x0, 0x48, 0xc4]), Ok("H")));
        assert_eq!(decode_qr(&[0x0, 0x0]).unwrap(), "");
        assert_eq!(decode_qr(&[0x0, 0x0, 0x1, 0x2, 0x3]).unwrap(), "");
    }
}
