//! Shared target-mask record and fixed-field codec.

use super::super::SpellCastError;
use super::{SpellTargetString, TargetLocation};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Lossless raw spell target-mask bits.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellTargetFlags(u32);

impl SpellTargetFlags {
    /// Object-target group: one packed GUID when any group bit is set.
    pub const OBJECT_TARGETS: u32 = 0x0001_8A02;
    /// Item-target group: one packed GUID when either bit is set.
    pub const ITEM_TARGETS: u32 = 0x0000_1010;
    /// Source-location selector.
    pub const SOURCE_LOCATION: u32 = 0x0000_0020;
    /// Destination-location selector.
    pub const DESTINATION_LOCATION: u32 = 0x0000_0040;
    /// Fixed 128-byte target-buffer selector.
    pub const STRING: u32 = 0x0000_2000;

    /// Constructs a mask without dropping or validating unknown bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns every raw mask bit.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Returns whether any bit in `mask` is set.
    #[must_use]
    pub const fn intersects(self, mask: u32) -> bool {
        self.0 & mask != 0
    }
}

/// Shared native spell-target record.
///
/// Layout: raw target-mask u32; optional object packed GUID for any bit in
/// `0x18A02`; optional item packed GUID for any bit in `0x1010`; optional
/// source and destination records, each packed transport GUID plus three f32
/// words; optional fixed 128-byte target buffer for bit `0x2000`. Fields are
/// independent and serialized in that order. Unknown mask bits are preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellCastTargets {
    flags: SpellTargetFlags,
    object_target: Option<Guid>,
    item_target: Option<Guid>,
    source: Option<TargetLocation>,
    destination: Option<TargetLocation>,
    target_string: Option<SpellTargetString>,
}

impl SpellCastTargets {
    /// Constructs targets while enforcing mask-selected field presence.
    ///
    /// # Errors
    /// Returns `ConditionalFieldMismatch` when any optional field does not
    /// match its native target-mask selector.
    pub fn try_new(
        flags: SpellTargetFlags,
        object_target: Option<Guid>,
        item_target: Option<Guid>,
        source: Option<TargetLocation>,
        destination: Option<TargetLocation>,
        target_string: Option<SpellTargetString>,
    ) -> Result<Self, SpellCastError> {
        let checks = [
            (
                "object_target",
                flags.intersects(SpellTargetFlags::OBJECT_TARGETS),
                object_target.is_some(),
            ),
            (
                "item_target",
                flags.intersects(SpellTargetFlags::ITEM_TARGETS),
                item_target.is_some(),
            ),
            (
                "source",
                flags.intersects(SpellTargetFlags::SOURCE_LOCATION),
                source.is_some(),
            ),
            (
                "destination",
                flags.intersects(SpellTargetFlags::DESTINATION_LOCATION),
                destination.is_some(),
            ),
            (
                "target_string",
                flags.intersects(SpellTargetFlags::STRING),
                target_string.is_some(),
            ),
        ];
        for (field, selected, present) in checks {
            if selected != present {
                return Err(SpellCastError::ConditionalFieldMismatch {
                    field,
                    selector: flags.bits(),
                    expected: selected,
                    present,
                });
            }
        }
        Ok(Self {
            flags,
            object_target,
            item_target,
            source,
            destination,
            target_string,
        })
    }

    /// Returns the complete raw mask, including unknown bits.
    pub const fn flags(self) -> SpellTargetFlags {
        self.flags
    }

    /// Returns the selected packed object-target GUID, if present.
    #[must_use]
    pub const fn object_target(self) -> Option<Guid> {
        self.object_target
    }

    /// Returns the selected packed item-target GUID, if present.
    #[must_use]
    pub const fn item_target(self) -> Option<Guid> {
        self.item_target
    }

    /// Returns the source location, if selected.
    #[must_use]
    pub const fn source(self) -> Option<TargetLocation> {
        self.source
    }

    /// Returns the destination location, if selected.
    #[must_use]
    pub const fn destination(self) -> Option<TargetLocation> {
        self.destination
    }

    /// Borrows the fixed 128-byte target buffer, if selected.
    #[must_use]
    pub const fn target_string(&self) -> Option<&SpellTargetString> {
        self.target_string.as_ref()
    }

    /// Returns the exact record length, including packed GUID widths.
    ///
    /// # Errors
    /// Returns checked-size errors if encoded-length arithmetic overflows.
    pub fn encoded_len(&self) -> Result<usize, SpellCastError> {
        let mut length = 4_usize;
        if let Some(guid) = self.object_target {
            length = checked_add(length, guid.encoded_packed_len(), "object target")?;
        }
        if let Some(guid) = self.item_target {
            length = checked_add(length, guid.encoded_packed_len(), "item target")?;
        }
        if let Some(location) = self.source {
            length = checked_add(length, location.encoded_len(), "source location")?;
        }
        if let Some(location) = self.destination {
            length = checked_add(length, location.encoded_len(), "destination location")?;
        }
        if self.target_string.is_some() {
            length = checked_add(length, SpellTargetString::LEN, "target string")?;
        }
        Ok(length)
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let flags = SpellTargetFlags::from_bits(reader.read_u32_le()?);
        let object_target = if flags.intersects(SpellTargetFlags::OBJECT_TARGETS) {
            Some(Guid::read_packed(reader)?)
        } else {
            None
        };
        let item_target = if flags.intersects(SpellTargetFlags::ITEM_TARGETS) {
            Some(Guid::read_packed(reader)?)
        } else {
            None
        };
        let source = if flags.intersects(SpellTargetFlags::SOURCE_LOCATION) {
            Some(TargetLocation::read(reader)?)
        } else {
            None
        };
        let destination = if flags.intersects(SpellTargetFlags::DESTINATION_LOCATION) {
            Some(TargetLocation::read(reader)?)
        } else {
            None
        };
        let target_string = if flags.intersects(SpellTargetFlags::STRING) {
            Some(SpellTargetString::new(
                reader.read_array::<{ SpellTargetString::LEN }>()?,
            ))
        } else {
            None
        };
        Self::try_new(
            flags,
            object_target,
            item_target,
            source,
            destination,
            target_string,
        )
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), SpellCastError> {
        writer.write_u32_le(self.flags.bits())?;
        if let Some(guid) = self.object_target {
            guid.write_packed(writer)?;
        }
        if let Some(guid) = self.item_target {
            guid.write_packed(writer)?;
        }
        if let Some(location) = self.source {
            location.write(writer)?;
        }
        if let Some(location) = self.destination {
            location.write(writer)?;
        }
        if let Some(target_string) = self.target_string {
            writer.write_bytes(target_string.as_bytes())?;
        }
        Ok(())
    }
}

fn checked_add(total: usize, amount: usize, field: &'static str) -> Result<usize, SpellCastError> {
    total
        .checked_add(amount)
        .ok_or(SpellCastError::LengthOverflow { field })
}
