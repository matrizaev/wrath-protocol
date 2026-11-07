//! Build-12340 object-update payloads: SMSG_UPDATE_OBJECT (S→C, `0x00A9`)
//! and SMSG_DESTROY_OBJECT (S→C, `0x00AA`). Bodies exclude world headers.
//!
//! Update-object starts with a u32 record count. Selector 4 is an optional,
//! first-only out-of-range list included in that count; selectors 0–3 and 5
//! carry their native record layouts. Values records retain raw sparse fields.
//! Create-record masks retain unknown bits. Packed GUIDs use shared semantic
//! decoding and canonical packed encoding. Successful decoding establishes
//! structure only, not object identity, cache completeness, or gameplay policy.
//!
//! Complete decoders reject trailing bytes. Encoders derive counts, reserve
//! owned output, and return no partial bytes on failure.

pub use self::error::ObjectUpdateError;
pub use self::movement::{
    CreateSpline, CreateSplineFacing, CreateSplineFields, LivingMovement, MovementRates,
};
pub use self::movement_block::{
    MovementBlock, MovementBlockBody, MovementBlockFields, UpdateFlags, VehicleUpdate,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::update::fields::UpdateFields;

mod error;
mod movement;
mod movement_block;

/// One counted `SMSG_UPDATE_OBJECT` record.
///
/// The record selector is carried by the enum variant. Create selectors remain
/// distinct even though their body layouts match. Out-of-range records are
/// constrained to position zero by [`SmsgUpdateObject::try_new`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum UpdateRecord {
    /// Selector 0: packed GUID followed by a raw sparse UpdateMask/value block.
    Values {
        /// Updated object GUID.
        guid: Guid,
        /// Sparse raw field words; field 2 is not required.
        fields: UpdateFields,
    },
    /// Selector 1: packed GUID followed by `MovementInfo`, nine rates, and
    /// optional create-spline state; no `UpdateFlag` u16 or create tails.
    Movement {
        /// Moving object GUID.
        guid: Guid,
        /// Native selector-1 movement body.
        movement: LivingMovement,
    },
    /// Selector 2: packed GUID, raw object-type byte, create movement block,
    /// then raw sparse update fields.
    CreateObject {
        /// Created object GUID.
        guid: Guid,
        /// Object-type catalog byte, retained even when not one of 0–7.
        object_type: u8,
        /// Create movement flags and selected body/tails.
        movement: MovementBlock,
        /// Sparse raw create values.
        fields: UpdateFields,
    },
    /// Selector 3: same body fields as selector 2, distinct wire selector.
    CreateObject2 {
        /// Created object GUID.
        guid: Guid,
        /// Object-type catalog byte, retained even when not one of 0–7.
        object_type: u8,
        /// Create movement flags and selected body/tails.
        movement: MovementBlock,
        /// Sparse raw create values.
        fields: UpdateFields,
    },
    /// Selector 4: count and packed GUID list; only legal as record zero.
    OutOfRangeObjects {
        /// Out-of-range object GUIDs, in wire order.
        guids: Vec<Guid>,
    },
    /// Selector 5: count and packed GUID list, valid in ordinary record order.
    NearObjects {
        /// Near object GUIDs, in wire order.
        guids: Vec<Guid>,
    },
}

impl UpdateRecord {
    fn read_body(reader: &mut Reader<'_>, selector: u8) -> Result<Self, ObjectUpdateError> {
        match selector {
            0 => Ok(Self::Values {
                guid: Guid::read_packed(reader)?,
                fields: UpdateFields::read_values(reader)?,
            }),
            1 => Ok(Self::Movement {
                guid: Guid::read_packed(reader)?,
                movement: LivingMovement::read(reader)?,
            }),
            2 | 3 => {
                let guid = Guid::read_packed(reader)?;
                let object_type = reader.read_u8()?;
                let movement = MovementBlock::read(reader)?;
                let fields = UpdateFields::read_values(reader)?;
                if selector == 2 {
                    Ok(Self::CreateObject {
                        guid,
                        object_type,
                        movement,
                        fields,
                    })
                } else {
                    Ok(Self::CreateObject2 {
                        guid,
                        object_type,
                        movement,
                        fields,
                    })
                }
            }
            4 | 5 => {
                let raw_count = reader.read_u32_le()?;
                let count = usize::try_from(raw_count).map_err(|_| {
                    ObjectUpdateError::Read(crate::codec::ReadError::LengthOverflow {
                        field: "object GUID-list count conversion",
                    })
                })?;
                let remaining = reader.remaining()?;
                if count > remaining {
                    return Err(ObjectUpdateError::Read(
                        crate::codec::ReadError::Truncated {
                            offset: reader.position(),
                            needed: count,
                            remaining,
                        },
                    ));
                }
                let mut guids = Vec::new();
                guids
                    .try_reserve_exact(count)
                    .map_err(|source| ObjectUpdateError::Allocation { source })?;
                for _ in 0..count {
                    guids.push(Guid::read_packed(reader)?);
                }
                if selector == 4 {
                    Ok(Self::OutOfRangeObjects { guids })
                } else {
                    Ok(Self::NearObjects { guids })
                }
            }
            value => Err(ObjectUpdateError::UnknownUpdateType { value }),
        }
    }

    fn encoded_len(&self) -> Result<usize, ObjectUpdateError> {
        match self {
            Self::Values { guid, fields } => checked_add(
                checked_add(1, guid.encoded_packed_len(), "VALUES record GUID length")?,
                fields.encoded_values_len()?,
                "VALUES record length",
            ),
            Self::Movement { guid, movement } => checked_add(
                checked_add(1, guid.encoded_packed_len(), "MOVEMENT record GUID length")?,
                movement.encoded_len()?,
                "MOVEMENT record length",
            ),
            Self::CreateObject {
                guid,
                movement,
                fields,
                ..
            }
            | Self::CreateObject2 {
                guid,
                movement,
                fields,
                ..
            } => {
                let prefix = checked_add(
                    checked_add(2, guid.encoded_packed_len(), "create record prefix length")?,
                    movement.encoded_len()?,
                    "create record movement length",
                )?;
                checked_add(
                    prefix,
                    fields.encoded_values_len()?,
                    "create record values length",
                )
            }
            Self::OutOfRangeObjects { guids } | Self::NearObjects { guids } => {
                let count = u32::try_from(guids.len()).map_err(|_| {
                    ObjectUpdateError::Write(crate::codec::WriteError::LengthOverflow {
                        field: "object GUID-list count",
                    })
                })?;
                let _ = count;
                let mut length = 5_usize;
                for guid in guids {
                    length = checked_add(
                        length,
                        guid.encoded_packed_len(),
                        "object GUID-list encoded length",
                    )?;
                }
                Ok(length)
            }
        }
    }

    fn write(&self, writer: &mut Writer) -> Result<(), ObjectUpdateError> {
        writer.write_u8(self.selector())?;
        match self {
            Self::Values { guid, fields } => {
                guid.write_packed(writer)?;
                fields.write_values(writer)?;
            }
            Self::Movement { guid, movement } => {
                guid.write_packed(writer)?;
                movement.write(writer)?;
            }
            Self::CreateObject {
                guid,
                object_type,
                movement,
                fields,
            }
            | Self::CreateObject2 {
                guid,
                object_type,
                movement,
                fields,
            } => {
                guid.write_packed(writer)?;
                writer.write_u8(*object_type)?;
                movement.write(writer)?;
                fields.write_values(writer)?;
            }
            Self::OutOfRangeObjects { guids } | Self::NearObjects { guids } => {
                let count = u32::try_from(guids.len()).map_err(|_| {
                    ObjectUpdateError::Write(crate::codec::WriteError::LengthOverflow {
                        field: "object GUID-list count",
                    })
                })?;
                writer.write_u32_le(count)?;
                for guid in guids {
                    guid.write_packed(writer)?;
                }
            }
        }
        Ok(())
    }

    const fn selector(&self) -> u8 {
        match self {
            Self::Values { .. } => 0,
            Self::Movement { .. } => 1,
            Self::CreateObject { .. } => 2,
            Self::CreateObject2 { .. } => 3,
            Self::OutOfRangeObjects { .. } => 4,
            Self::NearObjects { .. } => 5,
        }
    }
}

/// Complete server-to-client `SMSG_UPDATE_OBJECT` body.
///
/// The body is u32 counted, with count including an optional first selector-4
/// record. The count is derived from `records`; no old-build transport boolean
/// precedes it. No whole-object cache or mandatory `OBJECT_FIELD_TYPE` is used.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateObject {
    records: Vec<UpdateRecord>,
}

impl SmsgUpdateObject {
    /// Server opcode `SMSG_UPDATE_OBJECT` (`0x00A9`).
    pub const OPCODE: u16 = 0x00A9;

    /// Constructs an ordered record list, requiring selector 4 to be first-only.
    ///
    /// # Errors
    /// Returns [`ObjectUpdateError::OutOfRangeNotFirst`] for an out-of-range
    /// list at any nonzero position.
    pub fn try_new(records: Vec<UpdateRecord>) -> Result<Self, ObjectUpdateError> {
        for (index, record) in records.iter().enumerate() {
            if matches!(record, UpdateRecord::OutOfRangeObjects { .. }) && index != 0 {
                return Err(ObjectUpdateError::OutOfRangeNotFirst { index });
            }
        }
        Ok(Self { records })
    }

    /// Borrows ordered update records.
    #[must_use]
    pub fn records(&self) -> &[UpdateRecord] {
        &self.records
    }

    /// Decodes one complete unencrypted body and rejects trailing bytes.
    ///
    /// Count feasibility is checked against the minimum one selector byte per
    /// record before allocation. Nested GUID lists and masks validate their own
    /// byte feasibility before reserving or iterating.
    ///
    /// # Errors
    /// Returns typed truncation, trailing, count, selector, nested-layout, or
    /// allocation failures. No partial message escapes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ObjectUpdateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ObjectUpdateError> {
        let raw_count = reader.read_u32_le()?;
        let count = usize::try_from(raw_count).map_err(|_| {
            ObjectUpdateError::Read(crate::codec::ReadError::LengthOverflow {
                field: "update record count conversion",
            })
        })?;
        let remaining = reader.remaining()?;
        if count > remaining {
            return Err(ObjectUpdateError::Read(
                crate::codec::ReadError::Truncated {
                    offset: reader.position(),
                    needed: count,
                    remaining,
                },
            ));
        }
        let mut records = Vec::new();
        records
            .try_reserve_exact(count)
            .map_err(|source| ObjectUpdateError::Allocation { source })?;
        for index in 0..count {
            let selector = reader.read_u8()?;
            if selector == 4 && index != 0 {
                return Err(ObjectUpdateError::OutOfRangeNotFirst { index });
            }
            records.push(UpdateRecord::read_body(reader, selector)?);
        }
        Self::try_new(records)
    }

    /// Computes exact body size, including derived u32 record count.
    ///
    /// # Errors
    /// Returns checked length or count-width errors.
    pub fn encoded_body_len(&self) -> Result<usize, ObjectUpdateError> {
        let count = u32::try_from(self.records.len()).map_err(|_| {
            ObjectUpdateError::Write(crate::codec::WriteError::LengthOverflow {
                field: "update record count",
            })
        })?;
        let _ = count;
        let mut length = 4_usize;
        for record in &self.records {
            length = checked_add(length, record.encoded_len()?, "update object body length")?;
        }
        Ok(length)
    }

    /// Encodes into fresh owned bytes; failure exposes no partial body.
    ///
    /// # Errors
    /// Returns checked size, nested encoding, or allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, ObjectUpdateError> {
        let length = self.encoded_body_len()?;
        let count = u32::try_from(self.records.len()).map_err(|_| {
            ObjectUpdateError::Write(crate::codec::WriteError::LengthOverflow {
                field: "update record count",
            })
        })?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u32_le(count)?;
        for record in &self.records {
            record.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// Complete server-to-client `SMSG_DESTROY_OBJECT` body.
///
/// Wire layout is a full u64 little-endian GUID plus one boolean-like byte.
/// The native reader treats zero as false and every nonzero byte as true;
/// encoding canonicalizes to `0` or `1`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDestroyObject {
    guid: Guid,
    target_died: bool,
}

impl SmsgDestroyObject {
    /// Server opcode `SMSG_DESTROY_OBJECT` (`0x00AA`).
    pub const OPCODE: u16 = 0x00AA;

    /// Constructs a destroy notification.
    pub const fn new(guid: Guid, target_died: bool) -> Self {
        Self { guid, target_died }
    }

    /// Returns the full object GUID.
    #[must_use = "use returned object GUID"]
    pub const fn guid(self) -> Guid {
        self.guid
    }

    /// Returns native nonzero-byte death interpretation.
    #[must_use]
    pub const fn target_died(self) -> bool {
        self.target_died
    }

    /// Decodes exactly nine body bytes; nonzero death octets become `true`.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ObjectUpdateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ObjectUpdateError> {
        let guid = Guid::read_full(reader)?;
        let target_died = reader.read_u8()? != 0;
        Ok(Self { guid, target_died })
    }

    /// Exact body length, always nine bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes a full GUID and canonical death byte into fresh owned bytes.
    ///
    /// # Errors
    /// Returns allocation or checked writer failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, ObjectUpdateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(u8::from(self.target_died))?;
        Ok(writer.finish())
    }
}

fn checked_add(left: usize, right: usize, field: &'static str) -> Result<usize, ObjectUpdateError> {
    left.checked_add(right).ok_or(ObjectUpdateError::Write(
        crate::codec::WriteError::LengthOverflow { field },
    ))
}
