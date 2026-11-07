//! `SMSG_CALENDAR_COMMAND_RESULT` (S→C, opcode `0x043D`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Calendar command result with two native NUL-terminated strings.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarCommandResult {
    /// Raw first u32 result-context value.
    pub result_context: u32,
    /// First text field; native destination capacity is 128 bytes including NUL.
    pub parameter: WireCString,
    /// Second text field; native destination capacity is 48 bytes including NUL.
    pub secondary_text: WireCString,
    /// Raw result code.
    pub result: u32,
}

impl SmsgCalendarCommandResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x043D;

    /// Decodes u32, two bounded strings, and a final u32.
    ///
    /// # Errors
    /// Returns reader, primitive, string-bound, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let result_context = reader.read_u32_le()?;
        let parameter =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 128, 5)?;
        let secondary_text =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 48, 4)?;
        let result = reader.read_u32_le()?;
        Ok(Self {
            result_context,
            parameter,
            secondary_text,
            result,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-bound or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let mut length = add_len(
            8,
            c_string_len(&self.parameter, "command-result parameter", Some(127))?,
            "command-result body",
        )?;
        length = add_len(
            length,
            c_string_len(
                &self.secondary_text,
                "command-result secondary text",
                Some(47),
            )?,
            "command-result body",
        )?;
        Ok(length)
    }

    /// Encodes both native strings without interpreting result values.
    ///
    /// # Errors
    /// Returns string-bound, allocation, primitive, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.result_context)?;
        self.parameter.write_terminated(&mut writer)?;
        self.secondary_text.write_terminated(&mut writer)?;
        writer.write_u32_le(self.result)?;
        Ok(writer.finish())
    }
}
