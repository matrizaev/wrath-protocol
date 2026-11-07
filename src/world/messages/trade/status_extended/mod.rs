//! Wire message: `SMSG_TRADE_STATUS_EXTENDED` (S→C, opcode `0x0121`).

use std::collections::TryReserveError;

use super::TradeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One fixed 73-byte native trade-item record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TradeItem {
    /// Raw trade-slot octet.
    pub slot: u8,
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw display identifier.
    pub display_id: u32,
    /// Raw stack count.
    pub stack_count: u32,
    /// Raw wrapped word; native reader does not normalize it to bool.
    pub wrapped: u32,
    /// Full gift-creator GUID.
    pub gift_creator: Guid,
    /// Raw permanent-enchantment identifier.
    pub enchantment: u32,
    /// Three raw socket-enchantment identifiers.
    pub socket_enchantments: [u32; 3],
    /// Full item-creator GUID.
    pub item_creator: Guid,
    /// Raw item spell charges.
    pub spell_charges: u32,
    /// Raw random-suffix factor.
    pub suffix_factor: u32,
    /// Raw random-property identifier.
    pub random_property_id: u32,
    /// Raw lock identifier.
    pub lock_id: u32,
    /// Raw maximum durability.
    pub max_durability: u32,
    /// Raw current durability.
    pub durability: u32,
}

impl TradeItem {
    /// Native wire record width.
    pub const ENCODED_BODY_LEN: usize = 73;

    fn decode(reader: &mut Reader<'_>) -> Result<Self, TradeError> {
        Ok(Self {
            slot: reader.read_u8()?,
            item_id: reader.read_u32_le()?,
            display_id: reader.read_u32_le()?,
            stack_count: reader.read_u32_le()?,
            wrapped: reader.read_u32_le()?,
            gift_creator: Guid::new(reader.read_u64_le()?),
            enchantment: reader.read_u32_le()?,
            socket_enchantments: [
                reader.read_u32_le()?,
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ],
            item_creator: Guid::new(reader.read_u64_le()?),
            spell_charges: reader.read_u32_le()?,
            suffix_factor: reader.read_u32_le()?,
            random_property_id: reader.read_u32_le()?,
            lock_id: reader.read_u32_le()?,
            max_durability: reader.read_u32_le()?,
            durability: reader.read_u32_le()?,
        })
    }

    fn encode(&self, writer: &mut Writer) -> Result<(), TradeError> {
        writer.write_u8(self.slot)?;
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.display_id)?;
        writer.write_u32_le(self.stack_count)?;
        writer.write_u32_le(self.wrapped)?;
        writer.write_u64_le(self.gift_creator.value())?;
        writer.write_u32_le(self.enchantment)?;
        for enchantment in self.socket_enchantments {
            writer.write_u32_le(enchantment)?;
        }
        writer.write_u64_le(self.item_creator.value())?;
        writer.write_u32_le(self.spell_charges)?;
        writer.write_u32_le(self.suffix_factor)?;
        writer.write_u32_le(self.random_property_id)?;
        writer.write_u32_le(self.lock_id)?;
        writer.write_u32_le(self.max_durability)?;
        writer.write_u32_le(self.durability)?;
        Ok(())
    }
}

/// Extended trade-update payload, including native state words and item stream.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TradeUpdate {
    /// Raw side octet. Native client uses it as an index without canonical-bool validation.
    pub side: u8,
    /// Raw trade identifier.
    pub trade_id: u32,
    /// Client-state counter word.
    pub client_state_index: u32,
    /// Trade-state counter word.
    pub state_index: u32,
    /// Raw trade money word.
    pub money: u32,
    /// Raw enchantment spell word.
    pub enchant_spell: u32,
    /// Zero or more complete records through the enclosing message end.
    pub items: Vec<TradeItem>,
}

impl TradeUpdate {
    const PREFIX_LEN: usize = 21;

    fn encoded_body_len(&self) -> Result<usize, TradeError> {
        let item_bytes = self
            .items
            .len()
            .checked_mul(TradeItem::ENCODED_BODY_LEN)
            .ok_or(TradeError::LengthOverflow {
                field: "extended trade item records",
            })?;
        Self::PREFIX_LEN
            .checked_add(item_bytes)
            .ok_or(TradeError::LengthOverflow {
                field: "extended trade update body",
            })
    }

    fn encode(&self, writer: &mut Writer) -> Result<(), TradeError> {
        writer.write_u8(self.side)?;
        writer.write_u32_le(self.trade_id)?;
        writer.write_u32_le(self.client_state_index)?;
        writer.write_u32_le(self.state_index)?;
        writer.write_u32_le(self.money)?;
        writer.write_u32_le(self.enchant_spell)?;
        for item in &self.items {
            item.encode(writer)?;
        }
        Ok(())
    }
}

/// Server-to-client extended trade-update body.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTradeStatusExtended {
    /// Lossless native update fields and variable record stream.
    pub update: TradeUpdate,
}

impl SmsgTradeStatusExtended {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0121;

    /// Decodes one complete body: a 21-byte prefix and zero or more 73-byte
    /// records. The record count is derived from the bounded body remainder;
    /// no fixed-seven limit or count field is applied.
    ///
    /// # Errors
    /// Returns truncation, a partial-record error, trailing bytes, or allocation
    /// failure. The input is borrowed and never modified.
    pub fn decode_body(input: &[u8]) -> Result<Self, TradeError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, TradeError> {
        let side = reader.read_u8()?;
        let trade_id = reader.read_u32_le()?;
        let client_state_index = reader.read_u32_le()?;
        let state_index = reader.read_u32_le()?;
        let money = reader.read_u32_le()?;
        let enchant_spell = reader.read_u32_le()?;
        let record_bytes_len = reader.remaining()?;
        if record_bytes_len % TradeItem::ENCODED_BODY_LEN != 0 {
            return Err(TradeError::PartialItemRecord {
                remaining: record_bytes_len,
                record_width: TradeItem::ENCODED_BODY_LEN,
            });
        }
        let item_count = record_bytes_len / TradeItem::ENCODED_BODY_LEN;
        let record_bytes = reader.take(record_bytes_len)?;
        let mut records = Reader::new(record_bytes);
        let mut items = Vec::new();
        items
            .try_reserve_exact(item_count)
            .map_err(|source: TryReserveError| TradeError::Allocation { source })?;
        for _ in 0..item_count {
            items.push(TradeItem::decode(&mut records)?);
        }
        records.finish()?;
        Ok(Self {
            update: TradeUpdate {
                side,
                trade_id,
                client_state_index,
                state_index,
                money,
                enchant_spell,
                items,
            },
        })
    }

    /// Returns exact body length with checked record-count arithmetic.
    ///
    /// # Errors
    /// Returns length-overflow errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, TradeError> {
        self.update.encoded_body_len()
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-length or output-allocation errors. No partial output
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, TradeError> {
        let body_len = self.update.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        self.update.encode(&mut writer)?;
        Ok(writer.finish())
    }
}
