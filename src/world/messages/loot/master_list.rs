//! Wire message: `SMSG_LOOT_MASTER_LIST` (S→C, opcode `0x02A4`).

use std::collections::TryReserveError;

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Counted list of full player GUIDs eligible for master-loot selection.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootMasterList {
    players: Vec<Guid>,
}

impl SmsgLootMasterList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A4;

    /// Constructs a list within native u8 count range.
    ///
    /// # Errors
    /// Returns [`LootError::CountTooLarge`] when list length exceeds 255.
    pub fn try_new(players: Vec<Guid>) -> Result<Self, LootError> {
        u8::try_from(players.len()).map_err(|_| LootError::CountTooLarge {
            count: players.len(),
            maximum: u8::MAX,
        })?;
        Ok(Self { players })
    }

    /// Borrows player GUIDs in wire order.
    #[must_use]
    pub fn players(&self) -> &[Guid] {
        &self.players
    }

    /// Decodes count followed by exactly that many full eight-byte GUIDs.
    ///
    /// Count feasibility and exact message boundary are checked before the
    /// vector allocation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, count, arithmetic, or
    /// allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        let count = usize::from(reader.read_u8()?);
        let records_len = count.checked_mul(8).ok_or(LootError::LengthOverflow {
            field: "master-loot GUID records",
        })?;
        let records = reader.take(records_len)?;

        let mut players = Vec::new();
        players
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| LootError::Allocation { source })?;
        let mut records_reader = Reader::new(records);
        for _ in 0..count {
            players.push(Guid::read_full(&mut records_reader)?);
        }
        records_reader.finish()?;
        Self::try_new(players)
    }

    /// Returns checked body length including count byte.
    ///
    /// # Errors
    /// Returns count or length-overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, LootError> {
        let count = u8::try_from(self.players.len()).map_err(|_| LootError::CountTooLarge {
            count: self.players.len(),
            maximum: u8::MAX,
        })?;
        let records_len = usize::from(count)
            .checked_mul(8)
            .ok_or(LootError::LengthOverflow {
                field: "master-loot GUID records",
            })?;
        1usize
            .checked_add(records_len)
            .ok_or(LootError::LengthOverflow {
                field: "master-loot list body",
            })
    }

    /// Encodes derived u8 count followed by full GUIDs.
    ///
    /// # Errors
    /// Returns count, checked-size, or output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let body_len = self.encoded_body_len()?;
        let count = u8::try_from(self.players.len()).map_err(|_| LootError::CountTooLarge {
            count: self.players.len(),
            maximum: u8::MAX,
        })?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u8(count)?;
        for player in &self.players {
            writer.write_u64_le(player.value())?;
        }
        Ok(writer.finish())
    }
}
