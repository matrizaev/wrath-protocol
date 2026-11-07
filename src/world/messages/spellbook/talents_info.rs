//! Server talent-information payloads with player/pet-specific branches.

use std::collections::TryReserveError;

use super::{InspectTalent, SpellbookError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw selector byte in `SMSG_TALENTS_INFO`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct TalentInfoType(u8);

impl TalentInfoType {
    /// Native player selector.
    pub const PLAYER: Self = Self(0);
    /// Native pet selector.
    pub const PET: Self = Self(1);

    /// Constructs selector without enum-range validation.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns raw selector byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Native dispatch treats zero as player and every nonzero byte as pet.
    #[must_use]
    pub const fn is_pet(self) -> bool {
        self.0 != 0
    }
}

/// One player talent group: counted talent records and counted glyph IDs.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct TalentInfoSpec {
    /// Talent records in wire order.
    pub talents: Vec<InspectTalent>,
    /// Raw glyph identifiers in wire order.
    pub glyphs: Vec<u16>,
}

impl TalentInfoSpec {
    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let talent_count = reader.read_u8()?;
        let talent_count_usize = usize::from(talent_count);
        let talent_bytes =
            talent_count_usize
                .checked_mul(5)
                .ok_or(SpellbookError::LengthOverflow {
                    field: "talent-info talent records",
                })?;
        let talent_region = talent_bytes
            .checked_add(1)
            .ok_or(SpellbookError::LengthOverflow {
                field: "talent-info talent and glyph-count region",
            })?;
        reader.require_remaining(talent_region)?;
        let mut talents = Vec::new();
        talents
            .try_reserve_exact(talent_count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "talent-info talents",
                source,
            })?;
        for _ in 0..talent_count {
            talents.push(InspectTalent::read(reader)?);
        }

        let glyph_count = reader.read_u8()?;
        let glyph_count_usize = usize::from(glyph_count);
        let glyph_bytes =
            glyph_count_usize
                .checked_mul(2)
                .ok_or(SpellbookError::LengthOverflow {
                    field: "talent-info glyph IDs",
                })?;
        reader.require_remaining(glyph_bytes)?;
        let mut glyphs = Vec::new();
        glyphs
            .try_reserve_exact(glyph_count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "talent-info glyphs",
                source,
            })?;
        for _ in 0..glyph_count {
            glyphs.push(reader.read_u16_le()?);
        }
        Ok(Self { talents, glyphs })
    }

    pub(super) fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u8(self.talents.len(), "talent-info talents")?;
        count_u8(self.glyphs.len(), "talent-info glyphs")?;
        let talents = self
            .talents
            .len()
            .checked_mul(5)
            .ok_or(SpellbookError::LengthOverflow {
                field: "talent-info talent records",
            })?;
        let glyphs = self
            .glyphs
            .len()
            .checked_mul(2)
            .ok_or(SpellbookError::LengthOverflow {
                field: "talent-info glyph IDs",
            })?;
        talents
            .checked_add(glyphs)
            .and_then(|length| length.checked_add(2))
            .ok_or(SpellbookError::LengthOverflow {
                field: "talent-info spec",
            })
    }

    pub(super) fn write(&self, writer: &mut Writer) -> Result<(), SpellbookError> {
        writer.write_u8(count_u8(self.talents.len(), "talent-info talents")?)?;
        for talent in &self.talents {
            talent.write(writer)?;
        }
        writer.write_u8(count_u8(self.glyphs.len(), "talent-info glyphs")?)?;
        for glyph in &self.glyphs {
            writer.write_u16_le(*glyph)?;
        }
        Ok(())
    }
}

/// Player/pet-specific contents selected by `TalentInfoType`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum TalentInfoData {
    /// Pet branch: one u8-counted list of talent records.
    Pet {
        /// Talent records in wire order.
        talents: Vec<InspectTalent>,
    },
    /// Player branch: u8-counted groups and selected-group byte.
    Player {
        /// Raw active-group selector.
        active_spec: u8,
        /// Talent groups in wire order.
        specs: Vec<TalentInfoSpec>,
    },
}

/// Talent state (`SMSG_TALENTS_INFO`, S→C, opcode `0x04C0`).
///
/// Body starts with raw selector byte and `u32` unspent points. Selector zero
/// carries player groups; any nonzero selector carries pet records, matching
/// native branch dispatch while retaining unknown selector values.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTalentsInfo {
    talent_type: TalentInfoType,
    points_left: u32,
    data: TalentInfoData,
}

impl SmsgTalentsInfo {
    /// Server-to-client opcode; canonical catalog name is `SMSG_TALENTS_INFO`.
    pub const OPCODE: u16 = 0x04C0;

    /// Constructs after validating selector/branch agreement and count widths.
    ///
    /// # Errors
    /// Returns `VariantMismatch` for selector/branch disagreement, or count and size errors.
    pub fn try_new(
        talent_type: TalentInfoType,
        points_left: u32,
        data: TalentInfoData,
    ) -> Result<Self, SpellbookError> {
        let data_is_pet = matches!(&data, TalentInfoData::Pet { .. });
        if talent_type.is_pet() != data_is_pet {
            return Err(SpellbookError::VariantMismatch {
                field: "SMSG_TALENTS_INFO branch",
                selector: talent_type.value(),
            });
        }
        match &data {
            TalentInfoData::Pet { talents } => {
                count_u8(talents.len(), "pet talent-info talents")?;
            }
            TalentInfoData::Player { specs, .. } => {
                count_u8(specs.len(), "talent-info specs")?;
                for spec in specs {
                    spec.encoded_body_len()?;
                }
            }
        }
        Ok(Self {
            talent_type,
            points_left,
            data,
        })
    }

    /// Returns raw selector value.
    pub const fn talent_type(&self) -> TalentInfoType {
        self.talent_type
    }

    /// Returns unspent talent-point word.
    #[must_use]
    pub const fn points_left(&self) -> u32 {
        self.points_left
    }

    /// Borrows selected player or pet branch.
    #[must_use]
    pub const fn data(&self) -> &TalentInfoData {
        &self.data
    }

    /// Decodes one complete player/pet layout and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, allocation, or checked-size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let talent_type = TalentInfoType::new(reader.read_u8()?);
        let points_left = reader.read_u32_le()?;
        let data = if talent_type.is_pet() {
            let count = reader.read_u8()?;
            let count_usize = usize::from(count);
            let minimum_bytes =
                count_usize
                    .checked_mul(5)
                    .ok_or(SpellbookError::LengthOverflow {
                        field: "pet talent-info records",
                    })?;
            reader.require_remaining(minimum_bytes)?;
            let mut talents = Vec::new();
            talents
                .try_reserve_exact(count_usize)
                .map_err(|source: TryReserveError| SpellbookError::Allocation {
                    field: "pet talent-info talents",
                    source,
                })?;
            for _ in 0..count {
                talents.push(InspectTalent::read(reader)?);
            }
            TalentInfoData::Pet { talents }
        } else {
            let spec_count = reader.read_u8()?;
            let active_spec = reader.read_u8()?;
            let spec_count_usize = usize::from(spec_count);
            let minimum_bytes =
                spec_count_usize
                    .checked_mul(2)
                    .ok_or(SpellbookError::LengthOverflow {
                        field: "talent-info spec minimum records",
                    })?;
            reader.require_remaining(minimum_bytes)?;
            let mut specs = Vec::new();
            specs
                .try_reserve_exact(spec_count_usize)
                .map_err(|source: TryReserveError| SpellbookError::Allocation {
                    field: "talent-info specs",
                    source,
                })?;
            for _ in 0..spec_count {
                specs.push(TalentInfoSpec::read(reader)?);
            }
            TalentInfoData::Player { active_spec, specs }
        };
        Self::try_new(talent_type, points_left, data)
    }

    /// Returns checked exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        let tail = match &self.data {
            TalentInfoData::Pet { talents } => {
                count_u8(talents.len(), "pet talent-info talents")?;
                talents
                    .len()
                    .checked_mul(5)
                    .and_then(|length| length.checked_add(1))
                    .ok_or(SpellbookError::LengthOverflow {
                        field: "pet talent-info body",
                    })?
            }
            TalentInfoData::Player { specs, .. } => {
                count_u8(specs.len(), "talent-info specs")?;
                let mut length = 2_usize;
                for spec in specs {
                    length = length.checked_add(spec.encoded_body_len()?).ok_or(
                        SpellbookError::LengthOverflow {
                            field: "player talent-info body",
                        },
                    )?;
                }
                length
            }
        };
        tail.checked_add(5).ok_or(SpellbookError::LengthOverflow {
            field: "talent-info body",
        })
    }

    /// Encodes raw selector, points, and selected branch.
    ///
    /// # Errors
    /// Returns count-width, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.talent_type.value())?;
        writer.write_u32_le(self.points_left)?;
        match &self.data {
            TalentInfoData::Pet { talents } => {
                writer.write_u8(count_u8(talents.len(), "pet talent-info talents")?)?;
                for talent in talents {
                    talent.write(&mut writer)?;
                }
            }
            TalentInfoData::Player { active_spec, specs } => {
                writer.write_u8(count_u8(specs.len(), "talent-info specs")?)?;
                writer.write_u8(*active_spec)?;
                for spec in specs {
                    spec.write(&mut writer)?;
                }
            }
        }
        Ok(writer.finish())
    }
}

fn count_u8(count: usize, field: &'static str) -> Result<u8, SpellbookError> {
    u8::try_from(count).map_err(|_| SpellbookError::CountOverflow {
        field,
        count,
        maximum: usize::from(u8::MAX),
    })
}
