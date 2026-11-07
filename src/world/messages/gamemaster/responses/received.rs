//! `SMSG_GMRESPONSE_RECEIVED` (S→C, opcode `0x04EF`).

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;
use crate::world::messages::gamemaster::GameMasterError;

const MESSAGE_MAX_CONTENT_BYTES: usize = 1_999;
const RESPONSE_MAX_CONTENT_BYTES: usize = 3_999;
const MESSAGE_MAX_WIRE_BYTES: usize = MESSAGE_MAX_CONTENT_BYTES + 1;
const RESPONSE_MAX_WIRE_BYTES: usize = RESPONSE_MAX_CONTENT_BYTES + 1;

/// Ticket response notification with one message and four fixed response lines.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgGmResponseReceived {
    response_id: u32,
    ticket_id: u32,
    message: WireCString,
    responses: [WireCString; 4],
}

impl SmsgGmResponseReceived {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04EF;

    /// Constructs a response after checking each native `CString` capacity.
    ///
    /// # Errors
    /// Returns [`GameMasterError::StringTooLong`] when message content exceeds
    /// 1,999 bytes or a response line exceeds 3,999 bytes.
    pub fn try_new(
        response_id: u32,
        ticket_id: u32,
        message: WireCString,
        responses: [WireCString; 4],
    ) -> Result<Self, GameMasterError> {
        validate_length("message", &message, MESSAGE_MAX_CONTENT_BYTES)?;
        for response in &responses {
            validate_length("response", response, RESPONSE_MAX_CONTENT_BYTES)?;
        }
        Ok(Self {
            response_id,
            ticket_id,
            message,
            responses,
        })
    }

    /// Returns the raw response identifier.
    #[must_use]
    pub const fn response_id(&self) -> u32 {
        self.response_id
    }

    /// Returns the raw ticket identifier.
    #[must_use]
    pub const fn ticket_id(&self) -> u32 {
        self.ticket_id
    }

    /// Borrows the raw response-message text.
    #[must_use]
    pub const fn message(&self) -> &WireCString {
        &self.message
    }

    /// Borrows the four response strings in native order.
    #[must_use]
    pub const fn responses(&self) -> &[WireCString; 4] {
        &self.responses
    }

    /// Decodes two IDs and exactly five bounded NUL-terminated strings.
    ///
    /// # Errors
    /// Returns truncation, native-capacity, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameMasterError> {
        let response_id = reader.read_u32_le()?;
        let ticket_id = reader.read_u32_le()?;
        let message =
            WireCString::read_from_reader_with_wire_limit(reader, MESSAGE_MAX_WIRE_BYTES)?;
        let responses = [
            WireCString::read_from_reader_with_wire_limit(reader, RESPONSE_MAX_WIRE_BYTES)?,
            WireCString::read_from_reader_with_wire_limit(reader, RESPONSE_MAX_WIRE_BYTES)?,
            WireCString::read_from_reader_with_wire_limit(reader, RESPONSE_MAX_WIRE_BYTES)?,
            WireCString::read_from_reader_with_wire_limit(reader, RESPONSE_MAX_WIRE_BYTES)?,
        ];
        Self::try_new(response_id, ticket_id, message, responses)
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns native-capacity, string-size, or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        validate_length("message", &self.message, MESSAGE_MAX_CONTENT_BYTES)?;
        let mut length = 8_usize;
        length = checked_add(length, self.message.encoded_nul_len()?, "response message")?;
        for response in &self.responses {
            validate_length("response", response, RESPONSE_MAX_CONTENT_BYTES)?;
            length = checked_add(length, response.encoded_nul_len()?, "response string")?;
        }
        Ok(length)
    }

    /// Encodes IDs and five bounded strings in wire order.
    ///
    /// # Errors
    /// Returns native-capacity, checked-size, allocation, or writer failures;
    /// partial output is not exposed.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.response_id)?;
        writer.write_u32_le(self.ticket_id)?;
        self.message.write_terminated(&mut writer)?;
        for response in &self.responses {
            response.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn validate_length(
    field: &'static str,
    value: &WireCString,
    maximum: usize,
) -> Result<(), GameMasterError> {
    let length = value.as_bytes().len();
    if length > maximum {
        return Err(GameMasterError::StringTooLong {
            field,
            length,
            maximum,
        });
    }
    Ok(())
}

fn checked_add(
    current: usize,
    amount: usize,
    field: &'static str,
) -> Result<usize, GameMasterError> {
    current
        .checked_add(amount)
        .ok_or(GameMasterError::LengthOverflow { field })
}
