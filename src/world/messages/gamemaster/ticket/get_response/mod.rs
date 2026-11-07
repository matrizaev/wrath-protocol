//! `SMSG_GMTICKET_GETTICKET` (S→C, opcode `0x0212`).

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, WireCString};
use crate::world::messages::gamemaster::GameMasterError;

const STATUS_WITH_TEXT: u32 = 6;
const TEXT_MAX_CONTENT_BYTES: usize = 1_999;
const TEXT_MAX_WIRE_BYTES: usize = TEXT_MAX_CONTENT_BYTES + 1;
const TEXT_TAIL_AFTER_CSTRING: usize = 15;

/// Ticket response selected by raw status; only status 6 carries text details.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgGmTicketGetTicket {
    status: u32,
    details: Option<TicketDetails>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TicketDetails {
    ticket_id: u32,
    text: WireCString,
    ticket_flag: u8,
    days_since_ticket_creation: F32Bits,
    days_since_oldest_ticket_creation: F32Bits,
    days_since_last_updated: F32Bits,
    escalation_status: u8,
    read_by_gm: u8,
}

impl SmsgGmTicketGetTicket {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0212;

    /// Constructs a response without text details.
    ///
    /// Every raw status except 6 selects this four-byte form.
    ///
    /// # Errors
    /// Returns [`GameMasterError::TicketStatusRequiresText`] for status 6.
    pub fn try_without_text(status: u32) -> Result<Self, GameMasterError> {
        if status == STATUS_WITH_TEXT {
            return Err(GameMasterError::TicketStatusRequiresText { status });
        }
        Ok(Self {
            status,
            details: None,
        })
    }

    /// Constructs the status-6 response and validates native text capacity.
    ///
    /// # Errors
    /// Returns [`GameMasterError::StringTooLong`] above 1,999 content bytes.
    #[expect(
        clippy::too_many_arguments,
        reason = "preserve approved constructor API for eight independently transmitted fields"
    )]
    pub fn try_with_text(
        ticket_id: u32,
        text: WireCString,
        ticket_flag: u8,
        days_since_ticket_creation: F32Bits,
        days_since_oldest_ticket_creation: F32Bits,
        days_since_last_updated: F32Bits,
        escalation_status: u8,
        read_by_gm: u8,
    ) -> Result<Self, GameMasterError> {
        validate_ticket_text(&text)?;
        Ok(Self {
            status: STATUS_WITH_TEXT,
            details: Some(TicketDetails {
                ticket_id,
                text,
                ticket_flag,
                days_since_ticket_creation,
                days_since_oldest_ticket_creation,
                days_since_last_updated,
                escalation_status,
                read_by_gm,
            }),
        })
    }

    /// Returns the raw ticket status.
    #[must_use]
    pub const fn status(&self) -> u32 {
        self.status
    }

    /// Returns the ticket ID when status 6 selected the text payload.
    #[must_use]
    pub const fn ticket_id(&self) -> Option<u32> {
        match &self.details {
            Some(details) => Some(details.ticket_id),
            None => None,
        }
    }

    /// Borrows ticket text when status 6 selected the text payload.
    #[must_use]
    pub fn text(&self) -> Option<&WireCString> {
        self.details.as_ref().map(|details| &details.text)
    }

    /// Returns the raw ticket category/flag octet when present.
    #[must_use]
    pub const fn ticket_flag(&self) -> Option<u8> {
        match &self.details {
            Some(details) => Some(details.ticket_flag),
            None => None,
        }
    }

    /// Returns the first raw time word when present.
    #[must_use]
    pub const fn days_since_ticket_creation(&self) -> Option<F32Bits> {
        match &self.details {
            Some(details) => Some(details.days_since_ticket_creation),
            None => None,
        }
    }

    /// Returns the oldest-ticket time word when present.
    #[must_use]
    pub const fn days_since_oldest_ticket_creation(&self) -> Option<F32Bits> {
        match &self.details {
            Some(details) => Some(details.days_since_oldest_ticket_creation),
            None => None,
        }
    }

    /// Returns the last-updated time word when present.
    #[must_use]
    pub const fn days_since_last_updated(&self) -> Option<F32Bits> {
        match &self.details {
            Some(details) => Some(details.days_since_last_updated),
            None => None,
        }
    }

    /// Returns the raw escalation-status octet when present.
    #[must_use]
    pub const fn escalation_status(&self) -> Option<u8> {
        match &self.details {
            Some(details) => Some(details.escalation_status),
            None => None,
        }
    }

    /// Returns the raw read-by-GM octet when present.
    #[must_use]
    pub const fn read_by_gm(&self) -> Option<u8> {
        match &self.details {
            Some(details) => Some(details.read_by_gm),
            None => None,
        }
    }

    /// Decodes one complete status-selected ticket response.
    ///
    /// Status 6 selects a bounded `CString` (at most 1,999 content bytes), three
    /// raw float words, and three raw octets. Other statuses have no tail.
    ///
    /// # Errors
    /// Returns truncation, invalid string, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameMasterError> {
        let status = reader.read_u32_le()?;
        let details = if status == STATUS_WITH_TEXT {
            let ticket_id = reader.read_u32_le()?;
            let text = WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
                reader,
                TEXT_MAX_WIRE_BYTES,
                TEXT_TAIL_AFTER_CSTRING,
            )?;
            let ticket_flag = reader.read_u8()?;
            let days_since_ticket_creation = F32Bits::from_bits(reader.read_u32_le()?);
            let days_since_oldest_ticket_creation = F32Bits::from_bits(reader.read_u32_le()?);
            let days_since_last_updated = F32Bits::from_bits(reader.read_u32_le()?);
            let escalation_status = reader.read_u8()?;
            let read_by_gm = reader.read_u8()?;
            Some(TicketDetails {
                ticket_id,
                text,
                ticket_flag,
                days_since_ticket_creation,
                days_since_oldest_ticket_creation,
                days_since_last_updated,
                escalation_status,
                read_by_gm,
            })
        } else {
            None
        };
        Ok(Self { status, details })
    }

    /// Returns exact body length for the selected status branch.
    ///
    /// # Errors
    /// Returns field-bound or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        let Some(details) = &self.details else {
            return Ok(4);
        };
        validate_ticket_text(&details.text)?;
        24_usize
            .checked_add(details.text.as_bytes().len())
            .ok_or(GameMasterError::LengthOverflow {
                field: "SMSG_GMTICKET_GETTICKET body length",
            })
    }

    /// Encodes one complete status-selected ticket response.
    ///
    /// # Errors
    /// Returns field-bound, checked-size, allocation, or writer errors without
    /// exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.status)?;
        if let Some(details) = &self.details {
            writer.write_u32_le(details.ticket_id)?;
            details.text.write_terminated(&mut writer)?;
            writer.write_u8(details.ticket_flag)?;
            writer.write_u32_le(details.days_since_ticket_creation.bits())?;
            writer.write_u32_le(details.days_since_oldest_ticket_creation.bits())?;
            writer.write_u32_le(details.days_since_last_updated.bits())?;
            writer.write_u8(details.escalation_status)?;
            writer.write_u8(details.read_by_gm)?;
        }
        Ok(writer.finish())
    }
}

fn validate_ticket_text(text: &WireCString) -> Result<(), GameMasterError> {
    let length = text.as_bytes().len();
    if length > TEXT_MAX_CONTENT_BYTES {
        return Err(GameMasterError::StringTooLong {
            field: "SMSG_GMTICKET_GETTICKET text",
            length,
            maximum: TEXT_MAX_CONTENT_BYTES,
        });
    }
    Ok(())
}
