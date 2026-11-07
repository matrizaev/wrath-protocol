//! Questgiver item request (`SMSG_QUESTGIVER_REQUEST_ITEMS`, opcode `0x018B`).

use super::{QuestError, QuestItemRequirement};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const FIXED_U32_BYTES: usize = 24;
const REQUIRED_ITEM_RECORD_LEN: usize = QuestItemRequirement::ENCODED_LEN;
const FIXED_TAIL_LEN: usize = 16;

/// Questgiver response containing required-item records and four trailing words.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverRequestItems {
    npc: Guid,
    quest_id: u32,
    title: WireCString,
    request_items_text: WireCString,
    emote_delay: u32,
    emote: u32,
    auto_finish: u32,
    flags1: u32,
    suggested_players: u32,
    required_money: u32,
    required_item_count: u32,
    required_items: Vec<QuestItemRequirement>,
    completable: u32,
    flags2: u32,
    flags3: u32,
    flags4: u32,
}

impl SmsgQuestgiverRequestItems {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x018B;

    /// Creates a request-items response with the native signed-count branch preserved.
    ///
    /// A count with its high bit set is read by native as nonpositive and has no
    /// item records. Other counts must match `required_items.len()` exactly.
    ///
    /// # Errors
    /// Returns a typed count-content mismatch or checked-size error.
    #[expect(
        clippy::too_many_arguments,
        reason = "wire payload exposes independent raw fields and a counted record vector"
    )]
    pub fn try_new(
        npc: Guid,
        quest_id: u32,
        title: WireCString,
        request_items_text: WireCString,
        emote_delay: u32,
        emote: u32,
        auto_finish: u32,
        flags1: u32,
        suggested_players: u32,
        required_money: u32,
        required_item_count: u32,
        required_items: Vec<QuestItemRequirement>,
        completable: u32,
        flags2: u32,
        flags3: u32,
        flags4: u32,
    ) -> Result<Self, QuestError> {
        validate_required_item_count(required_item_count, required_items.len())?;
        Ok(Self {
            npc,
            quest_id,
            title,
            request_items_text,
            emote_delay,
            emote,
            auto_finish,
            flags1,
            suggested_players,
            required_money,
            required_item_count,
            required_items,
            completable,
            flags2,
            flags3,
            flags4,
        })
    }

    /// NPC GUID.
    pub const fn npc(&self) -> Guid {
        self.npc
    }

    /// Raw quest identifier.
    #[must_use]
    pub const fn quest_id(&self) -> u32 {
        self.quest_id
    }

    /// Raw title bytes, excluding wire NUL.
    #[must_use]
    pub fn title(&self) -> &WireCString {
        &self.title
    }

    /// Raw request-items text, excluding wire NUL.
    #[must_use]
    pub fn request_items_text(&self) -> &WireCString {
        &self.request_items_text
    }

    /// First raw emote-related word.
    #[must_use]
    pub const fn emote_delay(&self) -> u32 {
        self.emote_delay
    }

    /// Second raw emote-related word.
    #[must_use]
    pub const fn emote(&self) -> u32 {
        self.emote
    }

    /// Raw auto-finish word.
    #[must_use]
    pub const fn auto_finish(&self) -> u32 {
        self.auto_finish
    }

    /// Raw first flags word.
    #[must_use]
    pub const fn flags1(&self) -> u32 {
        self.flags1
    }

    /// Raw suggested-player word.
    #[must_use]
    pub const fn suggested_players(&self) -> u32 {
        self.suggested_players
    }

    /// Raw required-money word.
    #[must_use]
    pub const fn required_money(&self) -> u32 {
        self.required_money
    }

    /// Transmitted count word, retained including native signed-loop bit.
    #[must_use]
    pub const fn required_item_count(&self) -> u32 {
        self.required_item_count
    }

    /// Required-item records consumed by the native signed-positive loop.
    #[must_use]
    pub fn required_items(&self) -> &[QuestItemRequirement] {
        &self.required_items
    }

    /// Raw completable word.
    #[must_use]
    pub const fn completable(&self) -> u32 {
        self.completable
    }

    /// Raw trailing flags words.
    #[must_use]
    pub const fn trailing_flags(&self) -> [u32; 3] {
        [self.flags2, self.flags3, self.flags4]
    }

    /// Decodes fields, NUL strings, signed-positive counted records, and fixed tail.
    ///
    /// Native layout is: full GUID, quest ID, two `CStrings`, six u32 words,
    /// raw u32 item count, count-dependent 12-byte records when count is
    /// positive as signed i32, then four u32 words. A count with bit 31 set
    /// selects zero records. Feasibility is checked before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, malformed count feasibility, allocation, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let npc = Guid::new(reader.read_u64_le()?);
        let quest_id = reader.read_u32_le()?;
        let title = WireCString::try_from_bytes(reader.c_string()?)?;
        let request_items_text = WireCString::try_from_bytes(reader.c_string()?)?;
        let emote_delay = reader.read_u32_le()?;
        let emote = reader.read_u32_le()?;
        let auto_finish = reader.read_u32_le()?;
        let flags1 = reader.read_u32_le()?;
        let suggested_players = reader.read_u32_le()?;
        let required_money = reader.read_u32_le()?;
        let required_item_count = reader.read_u32_le()?;
        let item_count = effective_signed_count(required_item_count)?;
        let item_bytes =
            item_count
                .checked_mul(REQUIRED_ITEM_RECORD_LEN)
                .ok_or(QuestError::LengthOverflow {
                    field: "questgiver required-item record bytes",
                })?;
        let required_bytes =
            item_bytes
                .checked_add(FIXED_TAIL_LEN)
                .ok_or(QuestError::LengthOverflow {
                    field: "questgiver required items and fixed tail",
                })?;
        let remaining = reader.remaining()?;
        if required_bytes > remaining {
            return Err(QuestError::CountInfeasible {
                field: "questgiver required items",
                count: item_count,
                needed: required_bytes,
                remaining,
            });
        }
        let mut required_items = Vec::new();
        required_items
            .try_reserve_exact(item_count)
            .map_err(|source| QuestError::Allocation { source })?;
        for _ in 0..item_count {
            required_items.push(QuestItemRequirement::decode(reader)?);
        }
        let completable = reader.read_u32_le()?;
        let flags2 = reader.read_u32_le()?;
        let flags3 = reader.read_u32_le()?;
        let flags4 = reader.read_u32_le()?;
        Ok(Self {
            npc,
            quest_id,
            title,
            request_items_text,
            emote_delay,
            emote,
            auto_finish,
            flags1,
            suggested_players,
            required_money,
            required_item_count,
            required_items,
            completable,
            flags2,
            flags3,
            flags4,
        })
    }

    /// Returns exact body length after checked count and string-size arithmetic.
    ///
    /// # Errors
    /// Returns typed count-content or length-overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        validate_required_item_count(self.required_item_count, self.required_items.len())?;
        let strings_len = self
            .title
            .encoded_nul_len()?
            .checked_add(self.request_items_text.encoded_nul_len()?)
            .ok_or(QuestError::LengthOverflow {
                field: "questgiver string bytes",
            })?;
        let item_bytes = self
            .required_items
            .len()
            .checked_mul(REQUIRED_ITEM_RECORD_LEN)
            .ok_or(QuestError::LengthOverflow {
                field: "questgiver required-item record bytes",
            })?;
        12_usize
            .checked_add(strings_len)
            .and_then(|length| length.checked_add(FIXED_U32_BYTES))
            .and_then(|length| length.checked_add(4))
            .and_then(|length| length.checked_add(item_bytes))
            .and_then(|length| length.checked_add(FIXED_TAIL_LEN))
            .ok_or(QuestError::LengthOverflow {
                field: "questgiver request-items body",
            })
    }

    /// Encodes the complete body after preparing all counts and lengths.
    ///
    /// # Errors
    /// Returns typed string, count, size, or output-allocation errors. No
    /// partial output buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.npc.value())?;
        writer.write_u32_le(self.quest_id)?;
        self.title.write_terminated(&mut writer)?;
        self.request_items_text.write_terminated(&mut writer)?;
        writer.write_u32_le(self.emote_delay)?;
        writer.write_u32_le(self.emote)?;
        writer.write_u32_le(self.auto_finish)?;
        writer.write_u32_le(self.flags1)?;
        writer.write_u32_le(self.suggested_players)?;
        writer.write_u32_le(self.required_money)?;
        writer.write_u32_le(self.required_item_count)?;
        for item in &self.required_items {
            item.encode(&mut writer)?;
        }
        writer.write_u32_le(self.completable)?;
        writer.write_u32_le(self.flags2)?;
        writer.write_u32_le(self.flags3)?;
        writer.write_u32_le(self.flags4)?;
        Ok(writer.finish())
    }
}

fn effective_signed_count(count: u32) -> Result<usize, QuestError> {
    if count & 0x8000_0000 != 0 {
        return Ok(0);
    }
    usize::try_from(count).map_err(|_| QuestError::LengthOverflow {
        field: "questgiver signed item count conversion",
    })
}

fn validate_required_item_count(count: u32, actual: usize) -> Result<(), QuestError> {
    let expected = effective_signed_count(count)?;
    if expected == actual {
        Ok(())
    } else {
        Err(QuestError::CountContentMismatch {
            field: "questgiver required items",
            count,
            actual,
        })
    }
}
