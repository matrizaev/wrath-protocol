//! Wire message: `SMSG_RECEIVED_MAIL` (S→C), opcode `0x0285`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client `SMSG_RECEIVED_MAIL` body (`0x0285`), one f32 word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgReceivedMail {
    delay_bits: u32,
}

impl SmsgReceivedMail {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0285;

    /// Creates a notification from exact IEEE-754 f32 bits.
    pub const fn new(delay_bits: u32) -> Self {
        Self { delay_bits }
    }

    /// Exact f32 bit pattern read by native client.
    #[must_use]
    pub const fn delay_bits(self) -> u32 {
        self.delay_bits
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        Ok(Self::new(reader.read_u32_le()?))
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.delay_bits)?;
        Ok(writer.finish())
    }
}
