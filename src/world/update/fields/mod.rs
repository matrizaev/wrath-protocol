use std::collections::TryReserveError;

use thiserror::Error;

pub use self::container::{ContainerFields, ContainerFieldsMut};
pub use self::corpse::{CorpseFields, CorpseFieldsMut};
pub use self::dynamic_object::{DynamicObjectFields, DynamicObjectFieldsMut};
pub use self::game_object::{GameObjectFields, GameObjectFieldsMut};
pub use self::item::{ItemFields, ItemFieldsMut};
pub use self::object::{ObjectFields, ObjectFieldsMut};
pub use self::player::{PlayerFields, PlayerFieldsMut, SkillInfoValue, VisibleItemValue};
pub use self::unit::{UnitFields, UnitFieldsMut};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::{F32Bits, Guid};

mod container;
mod corpse;
mod dynamic_object;
mod game_object;
mod item;
mod object;
mod player;
mod unit;

/// Maximum number of u32 mask words accepted by the build-12340 client.
pub const MAX_MASK_WORD_COUNT: u8 = 42;

/// Highest word index representable by the build-12340 42-word mask.
pub const MAX_FIELD_INDEX: u16 = 1_343;

/// A build-12340 update-field word index.
///
/// The client reads at most 42 u32 mask words, so raw mask indices range from
/// zero through [`MAX_FIELD_INDEX`]. Object-specific scan bounds are separate.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct FieldIndex(u16);

impl FieldIndex {
    /// Constructs an index after checking the native mask-count boundary.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateFieldError::InvalidIndex`] above [`MAX_FIELD_INDEX`].
    pub fn new(index: u32) -> Result<Self, UpdateFieldError> {
        let index = u16::try_from(index).map_err(|_| UpdateFieldError::InvalidIndex { index })?;
        if index > MAX_FIELD_INDEX {
            return Err(UpdateFieldError::InvalidIndex {
                index: u32::from(index),
            });
        }
        Ok(Self(index))
    }

    /// Returns the raw word index.
    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }

    pub(crate) const fn from_catalog(index: u16) -> Self {
        Self(index)
    }
}

impl TryFrom<u16> for FieldIndex {
    type Error = UpdateFieldError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::new(u32::from(value))
    }
}

impl TryFrom<u32> for FieldIndex {
    type Error = UpdateFieldError;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

/// Errors while reading, writing, or accessing update-field values.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum UpdateFieldError {
    /// The values subrecord ended before its declared masks or values.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// Output-size validation or allocation failed.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// Fallible field storage allocation failed.
    #[error("could not reserve update-field storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// The native client rejects a values mask with more than 42 words.
    #[error("update-field mask has {count} words; maximum is {MAX_MASK_WORD_COUNT}")]
    InvalidMaskWordCount {
        /// Rejected mask-word count.
        count: u8,
    },
    /// A caller requested an index outside the mask-representable range.
    #[error("update-field index {index} exceeds maximum {MAX_FIELD_INDEX}")]
    InvalidIndex {
        /// Rejected raw word index.
        index: u32,
    },
    /// A caller requested element outside a named field group's word span.
    #[error("element {index} is outside update-field group {field} with {count} elements")]
    InvalidElement {
        /// Native field group name.
        field: &'static str,
        /// Rejected element index.
        index: usize,
        /// Number of elements in the group.
        count: usize,
    },
    /// A multiword field is only partially present in sparse values.
    #[error(
        "field at index {start:?} is partial: {present_words} of {expected_words} words present"
    )]
    PartialField {
        /// First word index of the field.
        start: FieldIndex,
        /// Number of words required for the field.
        expected_words: usize,
        /// Number of words present in the field.
        present_words: usize,
    },
}

/// Lossless sparse update values indexed by native u32 field word.
///
/// Presence is independent of value: explicitly present zero remains present.
/// Encoding trims trailing zero mask words; decoding accepts up to 42 padded
/// mask words and preserves every present index through 1343.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct UpdateFields {
    values: Vec<(FieldIndex, u32)>,
}

impl UpdateFields {
    /// Creates an empty values set.
    pub const fn new() -> Self {
        Self { values: Vec::new() }
    }

    /// Returns true when no field word is present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns number of present words, including explicitly present zeros.
    #[must_use]
    pub fn present_count(&self) -> usize {
        self.values.len()
    }

    /// Iterates present `(index, raw_word)` entries in ascending index order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (FieldIndex, u32)> + '_ {
        self.values.iter().map(|(index, value)| (*index, *value))
    }

    /// Gets a present raw word without interpreting its field meaning.
    #[must_use]
    pub fn get(&self, index: FieldIndex) -> Option<u32> {
        self.values
            .binary_search_by_key(&index, |(entry_index, _)| *entry_index)
            .ok()
            .and_then(|position| self.values.get(position).map(|(_, value)| *value))
    }

    /// Inserts or overwrites one raw word; zero remains explicitly present.
    ///
    /// A failed allocation leaves existing values unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateFieldError::Allocation`] if storage cannot grow.
    pub fn set(&mut self, index: FieldIndex, value: u32) -> Result<Option<u32>, UpdateFieldError> {
        match self
            .values
            .binary_search_by_key(&index, |(entry_index, _)| *entry_index)
        {
            Ok(position) => {
                let entry = self
                    .values
                    .get_mut(position)
                    .ok_or(WriteError::LengthOverflow {
                        field: "update-field existing entry",
                    })?;
                Ok(Some(std::mem::replace(&mut entry.1, value)))
            }
            Err(position) => {
                self.values
                    .try_reserve(1)
                    .map_err(|source| UpdateFieldError::Allocation { source })?;
                self.values.insert(position, (index, value));
                Ok(None)
            }
        }
    }

    /// Removes one present word.
    pub fn remove(&mut self, index: FieldIndex) -> Option<u32> {
        let position = self
            .values
            .binary_search_by_key(&index, |(entry_index, _)| *entry_index)
            .ok()?;
        Some(self.values.remove(position).1)
    }

    /// Reads a complete two-word GUID field, low word first.
    ///
    /// Partial wire presence is valid raw data but cannot form a complete GUID.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateFieldError::PartialField`] when exactly one word exists.
    pub fn get_guid(&self, start: FieldIndex) -> Result<Option<Guid>, UpdateFieldError> {
        let words = self.get_words(start, 2)?;
        match words {
            None => Ok(None),
            Some(words) => {
                let low = words.first().copied().ok_or(WriteError::LengthOverflow {
                    field: "update-field GUID low word",
                })?;
                let high = words.get(1).copied().ok_or(WriteError::LengthOverflow {
                    field: "update-field GUID high word",
                })?;
                Ok(Some(Guid::new(u64::from(low) | (u64::from(high) << 32))))
            }
        }
    }

    /// Writes both words of a GUID field after reserving required storage.
    ///
    /// The lower u32 word occupies `start`; upper word occupies `start + 1`.
    /// A failed reservation leaves existing values unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateFieldError::InvalidIndex`] if the second word exceeds
    /// the native mask boundary, or [`UpdateFieldError::Allocation`] if storage
    /// cannot grow.
    pub fn set_guid(&mut self, start: FieldIndex, value: Guid) -> Result<(), UpdateFieldError> {
        let raw = value.value();
        let words = [
            u32::try_from(raw & u64::from(u32::MAX)).map_err(|_| {
                UpdateFieldError::Write(WriteError::LengthOverflow {
                    field: "update-field GUID low word",
                })
            })?,
            u32::try_from(raw >> 32).map_err(|_| {
                UpdateFieldError::Write(WriteError::LengthOverflow {
                    field: "update-field GUID high word",
                })
            })?,
        ];
        self.set_words(start, &words)
    }

    /// Reads an entire named multiword field.
    ///
    /// Returns `None` when no words are present and `PartialField` when only a
    /// subset is present. The returned vector is independently owned.
    ///
    /// # Errors
    ///
    /// Returns `InvalidIndex`, `PartialField`, or `Allocation` when applicable.
    pub fn get_words(
        &self,
        start: FieldIndex,
        word_count: usize,
    ) -> Result<Option<Vec<u32>>, UpdateFieldError> {
        Self::validate_span(start, word_count)?;
        let mut present_words = 0_usize;
        for offset in 0..word_count {
            let index = Self::offset_index(start, offset)?;
            if self.get(index).is_some() {
                present_words = present_words
                    .checked_add(1)
                    .ok_or(ReadError::LengthOverflow {
                        field: "update-field present span count",
                    })?;
            }
        }
        if present_words == 0 {
            return Ok(None);
        }
        if present_words != word_count {
            return Err(UpdateFieldError::PartialField {
                start,
                expected_words: word_count,
                present_words,
            });
        }
        let mut words = Vec::new();
        words
            .try_reserve_exact(word_count)
            .map_err(|source| UpdateFieldError::Allocation { source })?;
        for offset in 0..word_count {
            let index = Self::offset_index(start, offset)?;
            let value = self.get(index).ok_or(ReadError::LengthOverflow {
                field: "update-field present span value",
            })?;
            words.push(value);
        }
        Ok(Some(words))
    }

    /// Writes a complete named multiword field transactionally.
    ///
    /// Span and allocation validation happen before any value changes.
    ///
    /// # Errors
    ///
    /// Returns `InvalidIndex` or `Allocation`; failure leaves `self` unchanged.
    pub fn set_words(&mut self, start: FieldIndex, words: &[u32]) -> Result<(), UpdateFieldError> {
        Self::validate_span(start, words.len())?;
        let mut additional = 0_usize;
        for offset in 0..words.len() {
            let index = Self::offset_index(start, offset)?;
            if self
                .values
                .binary_search_by_key(&index, |(entry_index, _)| *entry_index)
                .is_err()
            {
                additional = additional
                    .checked_add(1)
                    .ok_or(WriteError::LengthOverflow {
                        field: "update-field additional span count",
                    })?;
            }
        }
        self.values
            .try_reserve(additional)
            .map_err(|source| UpdateFieldError::Allocation { source })?;
        for (offset, value) in words.iter().enumerate() {
            let index = Self::offset_index(start, offset)?;
            self.set_prepared(index, *value)?;
        }
        Ok(())
    }

    /// Decodes one complete values subrecord and rejects trailing bytes.
    ///
    /// Layout: u8 mask-word count, that many LE u32 masks, then one LE u32 for
    /// each set bit in ascending word-index/bit-index order.
    ///
    /// # Errors
    ///
    /// Returns a typed read, allocation, mask-count, or field-index error. No input is modified.
    pub fn decode_values(input: &[u8]) -> Result<Self, UpdateFieldError> {
        let (fields, consumed) = Self::decode_values_prefix(input)?;
        let mut reader = Reader::new(input);
        let _ = reader.take(consumed)?;
        reader.finish()?;
        Ok(fields)
    }

    /// Decodes one values subrecord prefix and returns consumed byte count.
    ///
    /// # Errors
    ///
    /// Returns a typed read, allocation, mask-count, or field-index error for malformed input.
    pub fn decode_values_prefix(input: &[u8]) -> Result<(Self, usize), UpdateFieldError> {
        let mut reader = Reader::new(input);
        let fields = Self::read_values(&mut reader)?;
        Ok((fields, reader.position()))
    }

    pub(crate) fn read_values(reader: &mut Reader<'_>) -> Result<Self, UpdateFieldError> {
        let raw_mask_word_count = reader.read_u8()?;
        if raw_mask_word_count > MAX_MASK_WORD_COUNT {
            return Err(UpdateFieldError::InvalidMaskWordCount {
                count: raw_mask_word_count,
            });
        }
        let mask_word_count = usize::from(raw_mask_word_count);
        let mask_bytes_len = mask_word_count
            .checked_mul(4)
            .ok_or(ReadError::LengthOverflow {
                field: "update-field mask byte length",
            })?;
        let mask_bytes = reader.take(mask_bytes_len)?;
        let mut mask_reader = Reader::new(mask_bytes);
        let mut present_count = 0_usize;
        let mut highest_index = None;
        for word_index in 0..mask_word_count {
            let mask = mask_reader.read_u32_le()?;
            let word_start = word_index
                .checked_mul(32)
                .ok_or(ReadError::LengthOverflow {
                    field: "update-field mask word index",
                })?;
            for bit_index in 0..32_usize {
                if mask & (1_u32 << bit_index) != 0 {
                    present_count =
                        present_count
                            .checked_add(1)
                            .ok_or(ReadError::LengthOverflow {
                                field: "update-field present count",
                            })?;
                    highest_index = Some(word_start.checked_add(bit_index).ok_or(
                        ReadError::LengthOverflow {
                            field: "update-field index",
                        },
                    )?);
                }
            }
        }
        mask_reader.finish()?;
        if let Some(index) = highest_index {
            let raw_index = u32::try_from(index).map_err(|_| ReadError::LengthOverflow {
                field: "update-field index narrowing",
            })?;
            let _validated_index = FieldIndex::new(raw_index)?;
        }
        let value_bytes_len = present_count
            .checked_mul(4)
            .ok_or(ReadError::LengthOverflow {
                field: "update-field value byte length",
            })?;
        let value_bytes = reader.take(value_bytes_len)?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(present_count)
            .map_err(|source| UpdateFieldError::Allocation { source })?;
        let mut mask_reader = Reader::new(mask_bytes);
        let mut value_reader = Reader::new(value_bytes);
        for word_index in 0..mask_word_count {
            let mask = mask_reader.read_u32_le()?;
            let word_start = word_index
                .checked_mul(32)
                .ok_or(ReadError::LengthOverflow {
                    field: "update-field mask word index",
                })?;
            for bit_index in 0..32_usize {
                if mask & (1_u32 << bit_index) != 0 {
                    let index =
                        word_start
                            .checked_add(bit_index)
                            .ok_or(ReadError::LengthOverflow {
                                field: "update-field index",
                            })?;
                    let raw_index =
                        u32::try_from(index).map_err(|_| ReadError::LengthOverflow {
                            field: "update-field index narrowing",
                        })?;
                    let field_index = FieldIndex::new(raw_index)?;
                    values.push((field_index, value_reader.read_u32_le()?));
                }
            }
        }
        mask_reader.finish()?;
        value_reader.finish()?;
        Ok(Self { values })
    }

    /// Returns canonical encoded length for this values subrecord.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateFieldError::Write`] if checked size arithmetic fails.
    pub fn encoded_values_len(&self) -> Result<usize, UpdateFieldError> {
        let mask_word_count = self.mask_word_count()?;
        let mask_bytes_len = mask_word_count
            .checked_mul(4)
            .ok_or(WriteError::LengthOverflow {
                field: "update-field mask byte length",
            })?;
        let value_bytes_len =
            self.present_count()
                .checked_mul(4)
                .ok_or(WriteError::LengthOverflow {
                    field: "update-field value byte length",
                })?;
        1_usize
            .checked_add(mask_bytes_len)
            .and_then(|length| length.checked_add(value_bytes_len))
            .ok_or(UpdateFieldError::Write(WriteError::LengthOverflow {
                field: "update-field subrecord length",
            }))
    }

    /// Encodes canonical count/masks followed by present raw values.
    ///
    /// # Errors
    ///
    /// Returns [`UpdateFieldError::Write`] if sizing or output allocation fails.
    pub fn encode_values(&self) -> Result<Vec<u8>, UpdateFieldError> {
        let capacity = self.encoded_values_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        self.write_values(&mut writer)?;
        Ok(writer.finish())
    }

    pub(crate) fn write_values(&self, writer: &mut Writer) -> Result<(), UpdateFieldError> {
        let mask_word_count = self.mask_word_count()?;
        let count = u8::try_from(mask_word_count).map_err(|_| {
            UpdateFieldError::Write(WriteError::LengthOverflow {
                field: "update-field mask-word count",
            })
        })?;
        let mut masks = [0_u32; 42];
        for (index, _) in &self.values {
            let word = usize::from(index.0)
                .checked_div(32)
                .ok_or(WriteError::LengthOverflow {
                    field: "update-field mask word index",
                })?;
            let bit = usize::from(index.0)
                .checked_rem(32)
                .ok_or(WriteError::LengthOverflow {
                    field: "update-field mask bit index",
                })?;
            let mask = masks.get_mut(word).ok_or(WriteError::LengthOverflow {
                field: "update-field mask storage index",
            })?;
            *mask |= 1_u32 << bit;
        }
        writer.write_u8(count)?;
        for mask in masks.iter().take(mask_word_count) {
            writer.write_u32_le(*mask)?;
        }
        for (_, value) in &self.values {
            writer.write_u32_le(*value)?;
        }
        Ok(())
    }

    fn mask_word_count(&self) -> Result<usize, UpdateFieldError> {
        match self.values.last() {
            Some((last_index, _)) => usize::from(last_index.0)
                .checked_div(32)
                .and_then(|index| index.checked_add(1))
                .ok_or(UpdateFieldError::Write(WriteError::LengthOverflow {
                    field: "update-field mask-word count",
                })),
            None => Ok(0),
        }
    }

    fn validate_span(start: FieldIndex, word_count: usize) -> Result<(), UpdateFieldError> {
        let end =
            usize::from(start.0)
                .checked_add(word_count)
                .ok_or(WriteError::LengthOverflow {
                    field: "update-field span end",
                })?;
        let maximum_end =
            usize::from(MAX_FIELD_INDEX)
                .checked_add(1)
                .ok_or(WriteError::LengthOverflow {
                    field: "update-field maximum span end",
                })?;
        if end > maximum_end {
            let rejected_index = end.checked_sub(1).ok_or(WriteError::LengthOverflow {
                field: "update-field rejected span index",
            })?;
            let rejected =
                u32::try_from(rejected_index).map_err(|_| WriteError::LengthOverflow {
                    field: "update-field rejected span index narrowing",
                })?;
            return Err(UpdateFieldError::InvalidIndex { index: rejected });
        }
        Ok(())
    }

    fn offset_index(start: FieldIndex, offset: usize) -> Result<FieldIndex, UpdateFieldError> {
        let index = usize::from(start.0)
            .checked_add(offset)
            .ok_or(WriteError::LengthOverflow {
                field: "update-field span index",
            })?;
        let index = u32::try_from(index).map_err(|_| WriteError::LengthOverflow {
            field: "update-field span index narrowing",
        })?;
        FieldIndex::new(index)
    }

    fn set_prepared(&mut self, index: FieldIndex, value: u32) -> Result<(), UpdateFieldError> {
        match self
            .values
            .binary_search_by_key(&index, |(entry_index, _)| *entry_index)
        {
            Ok(position) => {
                let entry = self
                    .values
                    .get_mut(position)
                    .ok_or(WriteError::LengthOverflow {
                        field: "update-field prepared entry",
                    })?;
                entry.1 = value;
            }
            Err(position) => self.values.insert(position, (index, value)),
        }
        Ok(())
    }
}

pub(crate) fn field_index(index: u16) -> FieldIndex {
    FieldIndex::from_catalog(index)
}

pub(crate) fn array_index(
    start: u16,
    index: usize,
    count: usize,
    width: usize,
    field: &'static str,
) -> Result<FieldIndex, UpdateFieldError> {
    if index >= count {
        return Err(UpdateFieldError::InvalidElement {
            field,
            index,
            count,
        });
    }
    let offset = index.checked_mul(width).ok_or(WriteError::LengthOverflow {
        field: "update-field array element offset",
    })?;
    let raw_index = usize::from(start)
        .checked_add(offset)
        .ok_or(WriteError::LengthOverflow {
            field: "update-field array element index",
        })?;
    let raw_index = u32::try_from(raw_index).map_err(|_| WriteError::LengthOverflow {
        field: "update-field array element index narrowing",
    })?;
    FieldIndex::new(raw_index)
}

pub(crate) fn read_i32(fields: &UpdateFields, index: FieldIndex) -> Option<i32> {
    fields
        .get(index)
        .map(|value| i32::from_le_bytes(value.to_le_bytes()))
}

pub(crate) fn write_i32(
    fields: &mut UpdateFields,
    index: FieldIndex,
    value: i32,
) -> Result<(), UpdateFieldError> {
    fields.set(index, u32::from_le_bytes(value.to_le_bytes()))?;
    Ok(())
}

pub(crate) fn read_float(fields: &UpdateFields, index: FieldIndex) -> Option<F32Bits> {
    fields.get(index).map(F32Bits::from_bits)
}

pub(crate) fn write_float(
    fields: &mut UpdateFields,
    index: FieldIndex,
    value: F32Bits,
) -> Result<(), UpdateFieldError> {
    fields.set(index, value.bits())?;
    Ok(())
}

pub(crate) fn read_bytes(fields: &UpdateFields, index: FieldIndex) -> Option<[u8; 4]> {
    fields.get(index).map(u32::to_le_bytes)
}

pub(crate) fn write_bytes(
    fields: &mut UpdateFields,
    index: FieldIndex,
    value: [u8; 4],
) -> Result<(), UpdateFieldError> {
    fields.set(index, u32::from_le_bytes(value))?;
    Ok(())
}

pub(crate) fn read_shorts(fields: &UpdateFields, index: FieldIndex) -> Option<[u16; 2]> {
    fields.get(index).map(|value| {
        let [first_low, first_high, second_low, second_high] = value.to_le_bytes();
        [
            u16::from_le_bytes([first_low, first_high]),
            u16::from_le_bytes([second_low, second_high]),
        ]
    })
}

pub(crate) fn write_shorts(
    fields: &mut UpdateFields,
    index: FieldIndex,
    value: [u16; 2],
) -> Result<(), UpdateFieldError> {
    let [first, second] = value;
    let raw = u32::from(first) | (u32::from(second) << 16);
    fields.set(index, raw)?;
    Ok(())
}

pub(crate) fn read_guid(
    fields: &UpdateFields,
    index: FieldIndex,
) -> Result<Option<Guid>, UpdateFieldError> {
    fields.get_guid(index)
}

pub(crate) fn write_guid(
    fields: &mut UpdateFields,
    index: FieldIndex,
    value: Guid,
) -> Result<(), UpdateFieldError> {
    fields.set_guid(index, value)
}

pub(crate) fn read_record<const N: usize>(
    fields: &UpdateFields,
    index: FieldIndex,
) -> Result<Option<[u32; N]>, UpdateFieldError> {
    let Some(words) = fields.get_words(index, N)? else {
        return Ok(None);
    };
    let record = words.try_into().map_err(|_| WriteError::LengthOverflow {
        field: "update-field fixed record width",
    })?;
    Ok(Some(record))
}

pub(crate) fn write_record<const N: usize>(
    fields: &mut UpdateFields,
    index: FieldIndex,
    value: [u32; N],
) -> Result<(), UpdateFieldError> {
    fields.set_words(index, &value)
}
