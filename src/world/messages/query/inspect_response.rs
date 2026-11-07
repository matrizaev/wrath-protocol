//! Wire message: `SMSG_INSPECT_RESULTS_UPDATE` (S→C, opcode 0x0115).

use super::QueryError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One mask-selected item, distinct from the talent-prefix packet at opcode 03F4.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InspectItem {
    /// Raw signed item word; negative values are not normalized.
    pub item: i32,
    /// Sixteen independent u16-mask-selected values in bit order.
    pub enchantments: [Option<u16>; 16],
    /// Unconditional u16 following selected enchantments.
    pub unknown: u16,
    /// Packed creator GUID on wire.
    pub creator: Guid,
    /// Unconditional terminal word.
    pub unknown_word: u32,
}

impl InspectItem {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let item = reader.read_i32_le()?;
        let mask = reader.read_u16_le()?;
        let count = usize::try_from(mask.count_ones()).map_err(|_| QueryError::LengthOverflow)?;
        let bytes = count.checked_mul(2).ok_or(QueryError::LengthOverflow)?;
        let mut selected = Reader::new(reader.take_with_minimum_remaining(bytes, 7)?);
        let mut enchantments = [None; 16];
        for (bit, enchantment) in enchantments.iter_mut().enumerate() {
            if mask & (1_u16 << bit) != 0 {
                *enchantment = Some(selected.read_u16_le()?);
            }
        }
        Ok(Self {
            item,
            enchantments,
            unknown: reader.read_u16_le()?,
            creator: Guid::read_packed(reader)?,
            unknown_word: reader.read_u32_le()?,
        })
    }

    fn mask(&self) -> u16 {
        self.enchantments
            .iter()
            .enumerate()
            .fold(0, |mask, (bit, value)| {
                mask | if value.is_some() { 1_u16 << bit } else { 0 }
            })
    }

    fn encoded_len(&self) -> Result<usize, QueryError> {
        self.enchantments.iter().flatten().try_fold(
            self.creator
                .encoded_packed_len()
                .checked_add(12)
                .ok_or(QueryError::LengthOverflow)?,
            |size, _| size.checked_add(2).ok_or(QueryError::LengthOverflow),
        )
    }

    fn write(&self, writer: &mut Writer) -> Result<(), QueryError> {
        writer.write_i32_le(self.item)?;
        writer.write_u16_le(self.mask())?;
        for value in self.enchantments.iter().flatten() {
            writer.write_u16_le(*value)?;
        }
        writer.write_u16_le(self.unknown)?;
        self.creator.write_packed(writer)?;
        writer.write_u32_le(self.unknown_word)?;
        Ok(())
    }
}

/// Complete 19-slot update. GUID/cache filtering remains caller application policy.
///
/// Outer bits 19..31 are retained but select no bodies in build 12340's receiver.
/// Low bits derive from independent optional slots, including present zero items.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInspectResultsUpdate {
    guid: Guid,
    high_mask_bits: u32,
    slots: [Option<InspectItem>; 19],
}

impl SmsgInspectResultsUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0115;

    /// Constructs an update; selected low bits derive from `slots`.
    ///
    /// # Errors
    /// Rejects low19 bits supplied as uninterpreted high bits.
    pub fn try_new(
        guid: Guid,
        high_mask_bits: u32,
        slots: [Option<InspectItem>; 19],
    ) -> Result<Self, QueryError> {
        if high_mask_bits & 0x0007_ffff != 0 {
            return Err(QueryError::InspectLowMaskBits {
                bits: high_mask_bits,
            });
        }
        Ok(Self {
            guid,
            high_mask_bits,
            slots,
        })
    }

    /// Returns semantic packed GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw unselected high13 bits.
    #[must_use]
    pub const fn high_mask_bits(&self) -> u32 {
        self.high_mask_bits
    }

    /// Borrows all19 independent slot alternatives in bit order.
    #[must_use]
    pub const fn slots(&self) -> &[Option<InspectItem>; 19] {
        &self.slots
    }

    /// Returns full mask, deriving low19 bits without discarding high bits.
    #[must_use]
    pub fn mask(&self) -> u32 {
        self.slots
            .iter()
            .enumerate()
            .fold(self.high_mask_bits, |mask, (bit, item)| {
                mask | if item.is_some() { 1_u32 << bit } else { 0 }
            })
    }

    /// Decodes complete body (5..=1020 bytes), rejecting tails and truncation.
    /// Fixed19 slots and16 enchantments bound loops. Packed GUIDs accept selected
    /// zero octets and encode canonically. No local GUID/cache state is required.
    /// Errors leave caller input/state unchanged.
    ///
    /// # Errors
    /// Returns typed read, GUID or length failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let guid = Guid::read_packed(reader)?;
        let mask = reader.read_u32_le()?;
        let count = usize::try_from((mask & 0x0007_ffff).count_ones())
            .map_err(|_| QueryError::LengthOverflow)?;
        let needed = count.checked_mul(13).ok_or(QueryError::LengthOverflow)?;
        let remaining = reader.remaining()?;
        if needed > remaining {
            return Err(ReadError::Truncated {
                offset: reader.position(),
                needed,
                remaining,
            }
            .into());
        }
        let mut slots = std::array::from_fn(|_| None);
        for (bit, item) in slots.iter_mut().enumerate() {
            if mask & (1_u32 << bit) != 0 {
                *item = Some(InspectItem::read(reader)?);
            }
        }
        Ok(Self {
            guid,
            high_mask_bits: mask & 0xfff8_0000,
            slots,
        })
    }

    /// Returns checked canonical size, including masks and packed GUID bytes.
    ///
    /// # Errors
    /// Returns length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        let base = self
            .guid
            .encoded_packed_len()
            .checked_add(4)
            .ok_or(QueryError::LengthOverflow)?;
        self.slots.iter().flatten().try_fold(base, |size, item| {
            size.checked_add(item.encoded_len()?)
                .ok_or(QueryError::LengthOverflow)
        })
    }

    /// Encodes privately reserved output. Errors expose no partial output/state.
    ///
    /// # Errors
    /// Returns checked size, allocation, GUID or write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.mask())?;
        for item in self.slots.iter().flatten() {
            item.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
