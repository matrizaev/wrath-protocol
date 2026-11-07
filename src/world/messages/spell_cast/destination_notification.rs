//! Wire message `SMSG_NOTIFY_DEST_LOC_SPELL_CAST` (S→C, opcode `0x048E`).

use super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Fixed-width native destination-location spell notification record.
///
/// Native handler requests 64 bytes, treats bytes `0..8` as a full GUID and
/// reads byte `56`; remaining bytes are retained without semantic
/// interpretation because neither pinned source defines this native-only
/// record. Native trailing-byte policy is unknown; this codec models the
/// observed 64-byte record, not packet framing.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNotifyDestLocSpellCast {
    caster: Guid,
    raw_middle: [u8; 48],
    selector: u8,
    raw_suffix: [u8; 7],
}

impl SmsgNotifyDestLocSpellCast {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x048E;
    /// Exact native record width.
    pub const BODY_LEN: usize = 64;

    /// Constructs the native fixed-width record.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        caster: Guid,
        raw_middle: [u8; 48],
        selector: u8,
        raw_suffix: [u8; 7],
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            caster,
            raw_middle,
            selector,
            raw_suffix,
        })
    }

    /// Returns leading full GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns preserved bytes at body offsets 8 through 55.
    #[must_use]
    pub const fn raw_middle(&self) -> &[u8; 48] {
        &self.raw_middle
    }

    /// Returns raw byte at body offset 56.
    #[must_use]
    pub const fn selector(self) -> u8 {
        self.selector
    }

    /// Returns preserved bytes at body offsets 57 through 63.
    #[must_use]
    pub const fn raw_suffix(&self) -> &[u8; 7] {
        &self.raw_suffix
    }

    /// Decodes exactly one 64-byte body and rejects any other length.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let caster = Guid::from_full_bytes(reader.read_array::<8>()?);
        let raw_middle = reader.read_array::<48>()?;
        let selector = reader.read_u8()?;
        let raw_suffix = reader.read_array::<7>()?;
        Self::try_new(caster, raw_middle, selector, raw_suffix)
    }

    /// Returns exact native record length, 64 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        Self::BODY_LEN
    }

    /// Encodes the fixed-width record without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(Self::BODY_LEN)?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_bytes(&self.raw_middle)?;
        writer.write_u8(self.selector)?;
        writer.write_bytes(&self.raw_suffix)?;
        Ok(writer.finish())
    }
}
