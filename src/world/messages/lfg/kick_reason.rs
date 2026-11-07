//! Native state-conditioned glue disconnect-reason body.

use std::fmt;

use super::LfgError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Native glue state relevant to `SMSG_KICK_REASON` decoding.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum KickReasonContext {
    /// Glue is uninitialized or suspended; no token seed can be read.
    InactiveOrSuspended,
    /// Glue is initialized and not suspended; remaining bytes select a token seed.
    Active,
}

/// `SMSG_KICK_REASON` (`0x03C5`, S→C).
///
/// Native handler accepts an empty body with default reason zero, otherwise
/// reads one reason byte. Only [`KickReasonContext::Active`] permits its
/// remaining bytes to select a fixed 16-byte token seed. The caller supplies
/// reviewed glue state; codec never infers it from body bytes.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgKickReason {
    /// Raw disconnect reason byte; `None` preserves native empty-body default.
    pub reason: Option<u8>,
    /// Optional fixed-width token seed read in active glue state.
    ///
    /// Debug output omits seed bytes because native passes them to token-seed initialization.
    pub token_seed: Option<[u8; 16]>,
}

impl fmt::Debug for SmsgKickReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SmsgKickReason")
            .field("reason", &self.reason)
            .field("token_seed_present", &self.token_seed.is_some())
            .finish()
    }
}

impl SmsgKickReason {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x03C5;

    /// Decodes one complete body using caller-supplied native glue state.
    ///
    /// Empty body retains native default reason; active state permits exactly
    /// 16 seed bytes after a reason. Inactive/suspended state rejects any suffix.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8], context: KickReasonContext) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader, context)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
        context: KickReasonContext,
    ) -> Result<Self, LfgError> {
        let reason = if reader.remaining()? == 0 {
            None
        } else {
            Some(reader.read_u8()?)
        };
        let token_seed = match (context, reader.remaining()?) {
            (_, 0) | (KickReasonContext::InactiveOrSuspended, _) => None,
            (KickReasonContext::Active, _) => Some(reader.read_array::<16>()?),
        };
        Ok(Self { reason, token_seed })
    }

    /// Returns checked complete body width.
    ///
    /// # Errors
    /// Returns `LfgError` if seed is present without the reason byte.
    pub fn encoded_body_len(self) -> Result<usize, LfgError> {
        match (self.reason, self.token_seed) {
            (None, None) => Ok(0),
            (Some(_), None) => Ok(1),
            (Some(_), Some(_)) => Ok(17),
            (None, Some(_)) => Err(LfgError::InvalidConditionalState {
                field: "token seed",
                value: 0,
            }),
        }
    }

    /// Encodes the complete body.
    ///
    /// # Errors
    /// Returns `LfgError` if seed is present without the reason byte or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        if let Some(reason) = self.reason {
            writer.write_u8(reason)?;
        }
        if let Some(seed) = self.token_seed {
            writer.write_bytes(&seed)?;
        }
        Ok(writer.finish())
    }
}
