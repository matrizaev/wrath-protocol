use super::{
    CombatControlError, decode_empty, decode_full_guid_pair, encode_empty, encode_full_guid_pair,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Lossless duel-winner reason byte.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct DuelWinnerReason(u8);

impl DuelWinnerReason {
    /// Preserves any wire value without imposing gameplay meaning.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the raw reason byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// Server duel request (`SMSG_DUEL_REQUESTED`, S→C, opcode `0x0167`).
///
/// Body: full arbiter GUID followed by full initiator GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDuelRequested {
    arbiter: Guid,
    initiator: Guid,
}

impl SmsgDuelRequested {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0167;

    /// Creates the request's arbiter/initiator pair.
    pub const fn new(arbiter: Guid, initiator: Guid) -> Self {
        Self { arbiter, initiator }
    }

    /// Returns arbiter GUID.
    pub const fn arbiter(&self) -> Guid {
        self.arbiter
    }

    /// Returns initiator GUID.
    pub const fn initiator(&self) -> Guid {
        self.initiator
    }

    /// Decodes exactly two full GUIDs.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let (arbiter, initiator) = decode_full_guid_pair(input)?;
        Ok(Self::new(arbiter, initiator))
    }

    /// Returns exact body length: sixteen bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(16)
    }

    /// Encodes full arbiter and initiator GUIDs.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        encode_full_guid_pair(self.arbiter, self.initiator)
    }
}

/// Empty server duel out-of-bounds event (`SMSG_DUEL_OUTOFBOUNDS`, S→C,
/// opcode `0x0168`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDuelOutOfBounds;

impl SmsgDuelOutOfBounds {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0168;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Empty server duel in-bounds event (`SMSG_DUEL_INBOUNDS`, S→C,
/// opcode `0x0169`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDuelInBounds;

impl SmsgDuelInBounds {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0169;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Server duel completion notification (`SMSG_DUEL_COMPLETE`, S→C,
/// opcode `0x016A`).
///
/// Body is one raw byte. The native client branches on zero/nonzero, but codec
/// preserves all values rather than normalizing to `bool`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDuelComplete {
    ended_without_interruption: u8,
}

impl SmsgDuelComplete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x016A;

    /// Creates a completion value preserving its raw byte.
    pub const fn new(ended_without_interruption: u8) -> Self {
        Self {
            ended_without_interruption,
        }
    }

    /// Returns raw completion byte.
    #[must_use]
    pub const fn ended_without_interruption(&self) -> u8 {
        self.ended_without_interruption
    }

    /// Decodes one raw byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = reader.read_u8()?;
        reader.finish()?;
        Ok(Self::new(value))
    }

    /// Returns exact body length: one byte.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(1)
    }

    /// Encodes the raw completion byte.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.ended_without_interruption)?;
        Ok(writer.finish())
    }
}

/// Server duel-winner notification (`SMSG_DUEL_WINNER`, S→C, opcode `0x016B`).
///
/// Body: raw reason byte, opponent name as NUL-terminated bytes, then initiator
/// name as NUL-terminated bytes. Names are not interpreted as UTF-8.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDuelWinner {
    reason: DuelWinnerReason,
    opponent_name: WireCString,
    initiator_name: WireCString,
}

impl SmsgDuelWinner {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x016B;

    /// Creates a winner message with validated NUL-free name bytes.
    pub const fn new(
        reason: DuelWinnerReason,
        opponent_name: WireCString,
        initiator_name: WireCString,
    ) -> Self {
        Self {
            reason,
            opponent_name,
            initiator_name,
        }
    }

    /// Returns raw reason byte.
    pub const fn reason(&self) -> DuelWinnerReason {
        self.reason
    }

    /// Borrows opponent name bytes.
    #[must_use]
    pub fn opponent_name(&self) -> &WireCString {
        &self.opponent_name
    }

    /// Borrows initiator name bytes.
    #[must_use]
    pub fn initiator_name(&self) -> &WireCString {
        &self.initiator_name
    }

    /// Decodes two terminated names and rejects trailing bytes before allocating.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatControlError> {
        let reason = DuelWinnerReason::new(reader.read_u8()?);
        let opponent = WireCString::read_terminated_bytes(reader)?;
        let initiator = WireCString::read_terminated_bytes(reader)?;
        let opponent_name = WireCString::try_from_bytes(opponent)?;
        let initiator_name = WireCString::try_from_bytes(initiator)?;
        Ok(Self::new(reason, opponent_name, initiator_name))
    }

    /// Returns exact checked body length.
    /// # Errors
    /// Returns [`CombatControlError`] if validation or checked size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        let opponent_len = self.opponent_name.encoded_nul_len()?;
        let initiator_len = self.initiator_name.encoded_nul_len()?;
        1_usize
            .checked_add(opponent_len)
            .and_then(|length| length.checked_add(initiator_len))
            .ok_or(CombatControlError::LengthOverflow {
                field: "SMSG_DUEL_WINNER body",
            })
    }

    /// Encodes raw reason and both NUL-terminated names.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.reason.value())?;
        self.opponent_name.write_terminated(&mut writer)?;
        self.initiator_name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Client duel-acceptance response (`CMSG_DUEL_ACCEPTED`, C→S, opcode `0x016C`).
///
/// Body: one full arbiter GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDuelAccepted {
    arbiter: Guid,
}

impl CmsgDuelAccepted {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x016C;

    /// Creates a response for any raw arbiter GUID.
    pub const fn new(arbiter: Guid) -> Self {
        Self { arbiter }
    }

    /// Returns arbiter GUID.
    pub const fn arbiter(&self) -> Guid {
        self.arbiter
    }

    /// Decodes exactly one full GUID.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let arbiter = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Ok(Self::new(arbiter))
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(8)
    }

    /// Encodes the full arbiter GUID.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.arbiter.value())?;
        Ok(writer.finish())
    }
}

/// Client duel-cancellation response (`CMSG_DUEL_CANCELLED`, C→S,
/// opcode `0x016D`).
///
/// Body: one full arbiter GUID; this codec does not infer cancellation policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDuelCancelled {
    arbiter: Guid,
}

impl CmsgDuelCancelled {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x016D;

    /// Creates a response for any raw arbiter GUID.
    pub const fn new(arbiter: Guid) -> Self {
        Self { arbiter }
    }

    /// Returns arbiter GUID.
    pub const fn arbiter(&self) -> Guid {
        self.arbiter
    }

    /// Decodes exactly one full GUID.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let arbiter = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Ok(Self::new(arbiter))
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(8)
    }

    /// Encodes the full arbiter GUID.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.arbiter.value())?;
        Ok(writer.finish())
    }
}

/// Server duel countdown (`SMSG_DUEL_COUNTDOWN`, S→C, opcode `0x02B7`).
///
/// Body: one raw little-endian `u32` countdown value; no unit conversion occurs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDuelCountdown {
    value: u32,
}

impl SmsgDuelCountdown {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02B7;

    /// Creates a countdown with a raw wire value.
    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    /// Returns raw countdown value.
    #[must_use]
    pub const fn value(&self) -> u32 {
        self.value
    }

    /// Decodes one little-endian u32.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(value))
    }

    /// Returns exact body length: four bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(4)
    }

    /// Encodes the raw countdown value.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.value)?;
        Ok(writer.finish())
    }
}
