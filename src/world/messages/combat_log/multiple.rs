use super::error::CombatLogError;
use super::fixed::{SmsgSpellEnergizeLog, SmsgSpellHealLog};
use super::non_melee_damage::SmsgSpellNonMeleeDamageLog;
use super::periodic_aura::SmsgPeriodicAuraLog;
use super::spell_execute::SmsgSpellLogExecute;
use super::spell_lists::{SmsgSpellDispelLog, SmsgSpellStealLog};
use super::spell_log_miss::SmsgSpellLogMiss;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One record entry read by the native `0x014F` combat-log sub-parser.
///
/// Native code reads each entry as one raw little-endian `u32` and one raw
/// octet. Their application meanings are not established by the reviewed
/// client path.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CombatLog14fEntry {
    raw_word: u32,
    raw_octet: u8,
}

impl CombatLog14fEntry {
    /// Creates one native-observed `0x014F` entry.
    pub const fn new(raw_word: u32, raw_octet: u8) -> Self {
        Self {
            raw_word,
            raw_octet,
        }
    }

    /// Returns the raw little-endian `u32` value.
    #[must_use]
    pub const fn raw_word(self) -> u32 {
        self.raw_word
    }

    /// Returns the raw octet.
    #[must_use]
    pub const fn raw_octet(self) -> u8 {
        self.raw_octet
    }
}

/// Native-observed payload selected by inner opcode `0x014F`.
///
/// The build-12340 client reads two packed GUIDs, one raw `u32`, one raw
/// octet, a `u32` entry count, then that many five-byte entries. Field
/// semantics beyond these byte representations are intentionally unnamed.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CombatLog14f {
    first_guid: Guid,
    second_guid: Guid,
    raw_word: u32,
    raw_octet: u8,
    entries: Vec<CombatLog14fEntry>,
}

impl CombatLog14f {
    /// Inner opcode selecting this payload.
    pub const OPCODE: u32 = 0x014F;

    /// Creates one `0x014F` payload after validating count width and encoded size.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if the count or encoded body cannot be represented.
    pub fn try_new(
        first_guid: Guid,
        second_guid: Guid,
        raw_word: u32,
        raw_octet: u8,
        entries: Vec<CombatLog14fEntry>,
    ) -> Result<Self, CombatLogError> {
        let value = Self {
            first_guid,
            second_guid,
            raw_word,
            raw_octet,
            entries,
        };
        value.encoded_body_len()?;
        Ok(value)
    }

    /// Returns the first packed GUID.
    pub const fn first_guid(&self) -> Guid {
        self.first_guid
    }

    /// Returns the second packed GUID.
    pub const fn second_guid(&self) -> Guid {
        self.second_guid
    }

    /// Returns the raw `u32` field.
    #[must_use]
    pub const fn raw_word(&self) -> u32 {
        self.raw_word
    }

    /// Returns the raw octet field.
    #[must_use]
    pub const fn raw_octet(&self) -> u8 {
        self.raw_octet
    }

    /// Returns the counted entries.
    #[must_use]
    pub fn entries(&self) -> &[CombatLog14fEntry] {
        &self.entries
    }

    /// Decodes one complete native-observed payload.
    ///
    /// # Errors
    /// Returns an error for truncation, count infeasibility, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let mut reader = Reader::new(input);
        let first_guid = Guid::read_packed(&mut reader)?;
        let second_guid = Guid::read_packed(&mut reader)?;
        let raw_word = reader.read_u32_le()?;
        let raw_octet = reader.read_u8()?;
        let count = reader.read_u32_le()?;
        let count = usize::try_from(count).map_err(|_| CombatLogError::LengthOverflow {
            field: "0x014F entry count conversion",
        })?;
        let required = count.checked_mul(5).ok_or(CombatLogError::LengthOverflow {
            field: "0x014F entry bytes",
        })?;
        reader.require_remaining(required)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|source| CombatLogError::Read(ReadError::Allocation { source }))?;
        for _ in 0..count {
            entries.push(CombatLog14fEntry::new(
                reader.read_u32_le()?,
                reader.read_u8()?,
            ));
        }
        reader.finish()?;
        Self::try_new(first_guid, second_guid, raw_word, raw_octet, entries)
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns `LengthOverflow` if count conversion or size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        u32::try_from(self.entries.len()).map_err(|_| CombatLogError::LengthOverflow {
            field: "0x014F entry count",
        })?;
        let guid_bytes = self
            .first_guid
            .encoded_packed_len()
            .checked_add(self.second_guid.encoded_packed_len())
            .ok_or(CombatLogError::LengthOverflow {
                field: "0x014F packed GUIDs",
            })?;
        let fixed = guid_bytes
            .checked_add(9)
            .ok_or(CombatLogError::LengthOverflow {
                field: "0x014F fixed fields",
            })?;
        let entries = self
            .entries
            .len()
            .checked_mul(5)
            .ok_or(CombatLogError::LengthOverflow {
                field: "0x014F entry bytes",
            })?;
        fixed
            .checked_add(entries)
            .ok_or(CombatLogError::LengthOverflow {
                field: "0x014F body",
            })
    }

    /// Encodes the native-observed body without an opcode or frame header.
    ///
    /// # Errors
    /// Returns an error if size validation or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let count =
            u32::try_from(self.entries.len()).map_err(|_| CombatLogError::LengthOverflow {
                field: "0x014F entry count",
            })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.first_guid.write_packed(&mut writer)?;
        self.second_guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.raw_word)?;
        writer.write_u8(self.raw_octet)?;
        writer.write_u32_le(count)?;
        for entry in &self.entries {
            writer.write_u32_le(entry.raw_word)?;
            writer.write_u8(entry.raw_octet)?;
        }
        Ok(writer.finish())
    }
}

/// Typed payloads routed by native `ClientCombatLogMultiple` (`0x0514`).
///
/// Inner opcodes without a native dispatch entry use `UnknownNoPayload`; the
/// native default branch reads no payload for those values. This enum may gain
/// variants as additional nested payload routes are implemented.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CombatLogMultiplePayload {
    /// Native-observed inner opcode `0x014F`.
    Native14f(CombatLog14f),
    /// Inner opcode `0x0150`.
    SpellHeal(SmsgSpellHealLog),
    /// Inner opcode `0x0151`.
    SpellEnergize(SmsgSpellEnergizeLog),
    /// Inner opcode `0x024B`.
    SpellLogMiss(SmsgSpellLogMiss),
    /// Inner opcode `0x024C`.
    SpellLogExecute(SmsgSpellLogExecute),
    /// Inner opcode `0x024E`.
    PeriodicAura(SmsgPeriodicAuraLog),
    /// Inner opcode `0x0250`; this reuses SPEC-070's provisional body codec.
    SpellNonMeleeDamage(SmsgSpellNonMeleeDamageLog),
    /// Inner opcode `0x027B`.
    SpellDispel(SmsgSpellDispelLog),
    /// Inner opcode `0x0333`.
    SpellSteal(SmsgSpellStealLog),
    /// Inner opcode for which native batch dispatch consumes no payload.
    UnknownNoPayload {
        /// Raw inner opcode, preserved without narrowing.
        opcode: u32,
    },
}

impl CombatLogMultiplePayload {
    /// Returns the raw inner opcode.
    #[must_use]
    pub fn opcode(&self) -> u32 {
        match self {
            Self::Native14f(_) => CombatLog14f::OPCODE,
            Self::SpellHeal(_) => u32::from(SmsgSpellHealLog::OPCODE),
            Self::SpellEnergize(_) => u32::from(SmsgSpellEnergizeLog::OPCODE),
            Self::SpellLogMiss(_) => u32::from(SmsgSpellLogMiss::OPCODE),
            Self::SpellLogExecute(_) => u32::from(SmsgSpellLogExecute::OPCODE),
            Self::PeriodicAura(_) => u32::from(SmsgPeriodicAuraLog::OPCODE),
            Self::SpellNonMeleeDamage(_) => u32::from(SmsgSpellNonMeleeDamageLog::OPCODE),
            Self::SpellDispel(_) => u32::from(SmsgSpellDispelLog::OPCODE),
            Self::SpellSteal(_) => u32::from(SmsgSpellStealLog::OPCODE),
            Self::UnknownNoPayload { opcode } => *opcode,
        }
    }

    fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        match self {
            Self::Native14f(payload) => payload.encoded_body_len(),
            Self::SpellHeal(payload) => payload.encoded_body_len(),
            Self::SpellEnergize(payload) => payload.encoded_body_len(),
            Self::SpellLogMiss(payload) => payload.encoded_body_len(),
            Self::SpellLogExecute(payload) => payload.encoded_body_len(),
            Self::PeriodicAura(payload) => payload.encoded_body_len(),
            Self::SpellNonMeleeDamage(payload) => payload.encoded_body_len(),
            Self::SpellDispel(payload) => payload.encoded_body_len(),
            Self::SpellSteal(payload) => payload.encoded_body_len(),
            Self::UnknownNoPayload { .. } => Ok(0),
        }
    }

    fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        match self {
            Self::Native14f(payload) => payload.encode_body(),
            Self::SpellHeal(payload) => payload.encode_body(),
            Self::SpellEnergize(payload) => payload.encode_body(),
            Self::SpellLogMiss(payload) => payload.encode_body(),
            Self::SpellLogExecute(payload) => payload.encode_body(),
            Self::PeriodicAura(payload) => payload.encode_body(),
            Self::SpellNonMeleeDamage(payload) => payload.encode_body(),
            Self::SpellDispel(payload) => payload.encode_body(),
            Self::SpellSteal(payload) => payload.encode_body(),
            Self::UnknownNoPayload { .. } => Ok(Vec::new()),
        }
    }

    fn has_native_decoder(opcode: u32) -> bool {
        matches!(
            opcode,
            0x014F | 0x0150 | 0x0151 | 0x024B | 0x024C | 0x024E | 0x0250 | 0x027B | 0x0333
        )
    }
}

/// One inner combat-log record, including its native raw `u32` argument.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CombatLogMultipleRecord {
    raw_record_word: u32,
    payload: CombatLogMultiplePayload,
}

impl CombatLogMultipleRecord {
    /// Creates one record while preserving its raw `u32` argument.
    pub const fn new(raw_record_word: u32, payload: CombatLogMultiplePayload) -> Self {
        Self {
            raw_record_word,
            payload,
        }
    }

    /// Returns the raw `u32` read before the inner opcode.
    #[must_use]
    pub const fn raw_record_word(&self) -> u32 {
        self.raw_record_word
    }

    /// Returns the typed inner payload and its opcode.
    #[must_use]
    pub const fn payload(&self) -> &CombatLogMultiplePayload {
        &self.payload
    }
}

/// Server combat-log batch (`SMSG_SEND_ALL_COMBAT_LOG`, S→C, opcode `0x0514`).
///
/// Native body begins with a signed loop count and a raw `u32`; each positive
/// count entry contains another raw `u32`, a full-width inner opcode, then the
/// payload selected by the client's dispatch table. The client computes the
/// wrapping difference between the two raw `u32` words and passes it as an
/// additional parser argument. Reviewed body readers use their shared data
/// cursor rather than that argument as a byte bound. Neither word's semantic
/// meaning is established by the reviewed native path or pinned server sources.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCombatLogMultiple {
    record_count: i32,
    raw_header_word: u32,
    records: Vec<CombatLogMultipleRecord>,
}

impl SmsgCombatLogMultiple {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0514;

    /// Creates a batch from raw native header words and typed records.
    ///
    /// A positive count must match `records.len()`; zero or negative signed
    /// counts select no records in the native handler.
    ///
    /// # Errors
    /// Returns an error if count and record vector disagree or a native-decoded
    /// opcode is represented as an opaque no-payload record.
    pub fn new(
        record_count: i32,
        raw_header_word: u32,
        records: Vec<CombatLogMultipleRecord>,
    ) -> Result<Self, CombatLogError> {
        let expected = if record_count > 0 {
            usize::try_from(record_count).map_err(|_| CombatLogError::LengthOverflow {
                field: "combat-log batch record count",
            })?
        } else {
            0
        };
        if expected != records.len() {
            return Err(CombatLogError::RecordCountMismatch {
                declared: record_count,
                actual: records.len(),
            });
        }
        for record in &records {
            if let CombatLogMultiplePayload::UnknownNoPayload { opcode } = &record.payload
                && CombatLogMultiplePayload::has_native_decoder(*opcode)
            {
                return Err(CombatLogError::MissingNestedPayload { opcode: *opcode });
            }
        }
        Ok(Self {
            record_count,
            raw_header_word,
            records,
        })
    }

    /// Returns the signed count value used by the native loop condition.
    #[must_use]
    pub const fn record_count(&self) -> i32 {
        self.record_count
    }

    /// Returns the raw second header word.
    #[must_use]
    pub const fn raw_header_word(&self) -> u32 {
        self.raw_header_word
    }

    /// Returns the typed nested records.
    #[must_use]
    pub fn records(&self) -> &[CombatLogMultipleRecord] {
        &self.records
    }

    /// Decodes a body prefix and returns exact consumed length.
    ///
    /// Bytes after the declared records remain unconsumed, matching native
    /// handler behavior, which returns after its count-driven loop without an
    /// EOF check. Callers requiring a complete body should use [`Self::decode_body`].
    ///
    /// # Errors
    /// Returns an error for truncation, count infeasibility, malformed nested
    /// payloads, or allocation failure.
    pub fn decode_body_prefix(input: &[u8]) -> Result<(Self, usize), CombatLogError> {
        let mut reader = Reader::new(input);
        let record_count = reader.read_i32_le()?;
        let raw_header_word = reader.read_u32_le()?;
        let count = if record_count > 0 {
            usize::try_from(record_count).map_err(|_| CombatLogError::LengthOverflow {
                field: "combat-log batch record count",
            })?
        } else {
            0
        };
        let minimum_headers = count.checked_mul(8).ok_or(CombatLogError::LengthOverflow {
            field: "combat-log batch minimum record headers",
        })?;
        reader.require_remaining(minimum_headers)?;
        let mut records = Vec::new();
        records
            .try_reserve_exact(count)
            .map_err(|source| CombatLogError::Read(ReadError::Allocation { source }))?;
        for _ in 0..count {
            let raw_record_word = reader.read_u32_le()?;
            let opcode = reader.read_u32_le()?;
            let candidate = reader.peek(reader.remaining()?)?;
            let (payload, consumed) = Self::decode_payload(opcode, candidate)?;
            reader.take(consumed)?;
            records.push(CombatLogMultipleRecord::new(raw_record_word, payload));
        }
        let message = Self::new(record_count, raw_header_word, records)?;
        Ok((message, reader.position()))
    }

    /// Decodes one complete body and rejects bytes after its declared records.
    ///
    /// # Errors
    /// Returns an error for truncation, malformed nested payloads, count
    /// infeasibility, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatLogError> {
        let (message, consumed) = Self::decode_body_prefix(input)?;
        let mut reader = Reader::new(input);
        reader.take(consumed)?;
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact encoded body length with checked arithmetic.
    ///
    /// # Errors
    /// Returns an error if nested body sizing or checked arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, CombatLogError> {
        let mut length = 8_usize;
        for record in &self.records {
            length = length
                .checked_add(8)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "combat-log batch record header",
                })?;
            length = length
                .checked_add(record.payload.encoded_body_len()?)
                .ok_or(CombatLogError::LengthOverflow {
                    field: "combat-log batch body",
                })?;
        }
        Ok(length)
    }

    /// Encodes the batch body without an opcode or frame header.
    ///
    /// # Errors
    /// Returns an error if count validation, nested encoding, size arithmetic,
    /// or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatLogError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_i32_le(self.record_count)?;
        writer.write_u32_le(self.raw_header_word)?;
        for record in &self.records {
            writer.write_u32_le(record.raw_record_word)?;
            writer.write_u32_le(record.payload.opcode())?;
            writer.write_bytes(&record.payload.encode_body()?)?;
        }
        Ok(writer.finish())
    }

    fn decode_payload(
        opcode: u32,
        input: &[u8],
    ) -> Result<(CombatLogMultiplePayload, usize), CombatLogError> {
        match opcode {
            0x014F => decode_nested(input, CombatLog14f::decode_body)
                .map(|(value, consumed)| (CombatLogMultiplePayload::Native14f(value), consumed)),
            0x0150 => decode_nested(input, SmsgSpellHealLog::decode_body)
                .map(|(value, consumed)| (CombatLogMultiplePayload::SpellHeal(value), consumed)),
            0x0151 => {
                decode_nested(input, SmsgSpellEnergizeLog::decode_body).map(|(value, consumed)| {
                    (CombatLogMultiplePayload::SpellEnergize(value), consumed)
                })
            }
            0x024B => decode_nested(input, SmsgSpellLogMiss::decode_body)
                .map(|(value, consumed)| (CombatLogMultiplePayload::SpellLogMiss(value), consumed)),
            0x024C => {
                decode_nested(input, SmsgSpellLogExecute::decode_body).map(|(value, consumed)| {
                    (CombatLogMultiplePayload::SpellLogExecute(value), consumed)
                })
            }
            0x024E => decode_nested(input, SmsgPeriodicAuraLog::decode_body)
                .map(|(value, consumed)| (CombatLogMultiplePayload::PeriodicAura(value), consumed)),
            0x0250 => decode_nested(input, SmsgSpellNonMeleeDamageLog::decode_body).map(
                |(value, consumed)| {
                    (
                        CombatLogMultiplePayload::SpellNonMeleeDamage(value),
                        consumed,
                    )
                },
            ),
            0x027B => decode_nested(input, SmsgSpellDispelLog::decode_body)
                .map(|(value, consumed)| (CombatLogMultiplePayload::SpellDispel(value), consumed)),
            0x0333 => decode_nested(input, SmsgSpellStealLog::decode_body)
                .map(|(value, consumed)| (CombatLogMultiplePayload::SpellSteal(value), consumed)),
            _ => Ok((CombatLogMultiplePayload::UnknownNoPayload { opcode }, 0)),
        }
    }
}

fn decode_nested<T>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, CombatLogError>,
) -> Result<(T, usize), CombatLogError> {
    match decode(input) {
        Ok(value) => Ok((value, input.len())),
        Err(CombatLogError::Read(ReadError::TrailingBytes { offset, .. })) => {
            let prefix = input.get(..offset).ok_or(CombatLogError::LengthOverflow {
                field: "combat-log nested payload prefix",
            })?;
            decode(prefix).map(|value| (value, offset))
        }
        Err(error) => Err(error),
    }
}
