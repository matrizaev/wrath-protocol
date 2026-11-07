//! Quest POI query response (`SMSG_QUEST_POI_QUERY_RESPONSE`, opcode `0x01E4`).

use std::collections::TryReserveError;
use std::convert::TryFrom;

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw unsigned point coordinate pair from quest POI response.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestPoiPoint {
    x: u32,
    y: u32,
}

impl QuestPoiPoint {
    /// Creates a point while preserving both wire words.
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    /// Returns raw x-coordinate word.
    #[must_use]
    pub const fn x(&self) -> u32 {
        self.x
    }

    /// Returns raw y-coordinate word.
    #[must_use]
    pub const fn y(&self) -> u32 {
        self.y
    }
}

/// One POI wire record: seven u32 words, a u32 point count, then x/y u32 pairs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestPoi {
    id: u32,
    objective_id: u32,
    map_id: u32,
    area_id: u32,
    floor_id: u32,
    unknown1: u32,
    unknown2: u32,
    points: Vec<QuestPoiPoint>,
}

impl QuestPoi {
    /// Creates a POI record without filtering raw fields.
    ///
    /// # Errors
    /// Returns [`QuestError::CountTooLarge`] if point count exceeds `u32::MAX`.
    #[expect(
        clippy::too_many_arguments,
        reason = "wire record has seven independent words and a point vector"
    )]
    pub fn new(
        id: u32,
        objective_id: u32,
        map_id: u32,
        area_id: u32,
        floor_id: u32,
        unknown1: u32,
        unknown2: u32,
        points: Vec<QuestPoiPoint>,
    ) -> Result<Self, QuestError> {
        u32::try_from(points.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest POI points",
            count: points.len(),
            maximum: u32::MAX,
        })?;
        Ok(Self {
            id,
            objective_id,
            map_id,
            area_id,
            floor_id,
            unknown1,
            unknown2,
            points,
        })
    }

    /// Returns POI identifier word.
    #[must_use]
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Returns objective identifier word without catalog validation.
    #[must_use]
    pub const fn objective_id(&self) -> u32 {
        self.objective_id
    }

    /// Returns map identifier word.
    #[must_use]
    pub const fn map_id(&self) -> u32 {
        self.map_id
    }

    /// Returns area identifier word.
    #[must_use]
    pub const fn area_id(&self) -> u32 {
        self.area_id
    }

    /// Returns floor identifier word.
    #[must_use]
    pub const fn floor_id(&self) -> u32 {
        self.floor_id
    }

    /// Returns first undocumented raw word.
    #[must_use]
    pub const fn unknown1(&self) -> u32 {
        self.unknown1
    }

    /// Returns second undocumented raw word.
    #[must_use]
    pub const fn unknown2(&self) -> u32 {
        self.unknown2
    }

    /// Returns coordinate pairs in wire order.
    #[must_use]
    pub fn points(&self) -> &[QuestPoiPoint] {
        &self.points
    }
}

/// Quest-list wire record: u32 quest ID, u32 POI count, then counted POI records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestPoiList {
    quest_id: u32,
    pois: Vec<QuestPoi>,
}

impl QuestPoiList {
    /// Creates a quest POI list.
    ///
    /// # Errors
    /// Returns [`QuestError::CountTooLarge`] if POI count exceeds `u32::MAX`.
    pub fn new(quest_id: u32, pois: Vec<QuestPoi>) -> Result<Self, QuestError> {
        u32::try_from(pois.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest POI records",
            count: pois.len(),
            maximum: u32::MAX,
        })?;
        Ok(Self { quest_id, pois })
    }

    /// Returns raw quest ID.
    #[must_use]
    pub const fn quest_id(&self) -> u32 {
        self.quest_id
    }

    /// Returns POI records in wire order.
    #[must_use]
    pub fn pois(&self) -> &[QuestPoi] {
        &self.pois
    }
}

/// Server response: u32 quest count followed by counted quest lists and nested POI coordinates.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestPoiQueryResponse {
    quests: Vec<QuestPoiList>,
}

impl SmsgQuestPoiQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01E4;

    /// Creates a response without imposing application count limits.
    ///
    /// # Errors
    /// Returns [`QuestError::CountTooLarge`] if quest count exceeds `u32::MAX`.
    pub fn new(quests: Vec<QuestPoiList>) -> Result<Self, QuestError> {
        u32::try_from(quests.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest POI lists",
            count: quests.len(),
            maximum: u32::MAX,
        })?;
        Ok(Self { quests })
    }

    /// Returns quest POI lists in wire order.
    #[must_use]
    pub fn quests(&self) -> &[QuestPoiList] {
        &self.quests
    }

    /// Decodes nested quest, POI, and coordinate counts from one complete body.
    ///
    /// Every count is checked against the minimum remaining wire bytes before
    /// reserving its collection. No application count or output cap is applied.
    ///
    /// # Errors
    /// Returns typed truncation, count-feasibility, allocation, or trailing-byte
    /// errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let raw_quest_count = reader.read_u32_le()?;
        let quest_count =
            usize::try_from(raw_quest_count).map_err(|_| QuestError::LengthOverflow {
                field: "quest POI quest count conversion",
            })?;
        let quest_headers = quest_count
            .checked_mul(8)
            .ok_or(QuestError::LengthOverflow {
                field: "quest POI quest headers",
            })?;
        let remaining = reader.remaining()?;
        if quest_headers > remaining {
            return Err(QuestError::CountInfeasible {
                field: "quest POI quest lists",
                count: quest_count,
                needed: quest_headers,
                remaining,
            });
        }
        let mut quests = Vec::new();
        quests
            .try_reserve_exact(quest_count)
            .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
        for quest_index in 0..quest_count {
            let quest_id = reader.read_u32_le()?;
            let raw_poi_count = reader.read_u32_le()?;
            let remaining_quest_headers = quest_count
                .checked_sub(quest_index)
                .and_then(|count| count.checked_sub(1))
                .and_then(|count| count.checked_mul(8))
                .ok_or(QuestError::LengthOverflow {
                    field: "remaining quest POI headers",
                })?;
            let pois = decode_quest_pois(reader, raw_poi_count, remaining_quest_headers)?;
            quests.push(QuestPoiList { quest_id, pois });
        }
        Ok(Self { quests })
    }

    /// Returns exact encoded response body length with checked nested arithmetic.
    ///
    /// # Errors
    /// Returns typed length-overflow errors for any nested size calculation.
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        let mut length = 4_usize;
        for quest in &self.quests {
            length = length.checked_add(8).ok_or(QuestError::LengthOverflow {
                field: "quest POI response quest header",
            })?;
            for poi in &quest.pois {
                let point_bytes =
                    poi.points
                        .len()
                        .checked_mul(8)
                        .ok_or(QuestError::LengthOverflow {
                            field: "quest POI response point bytes",
                        })?;
                let poi_length =
                    32_usize
                        .checked_add(point_bytes)
                        .ok_or(QuestError::LengthOverflow {
                            field: "quest POI response record",
                        })?;
                length = length
                    .checked_add(poi_length)
                    .ok_or(QuestError::LengthOverflow {
                        field: "quest POI response body",
                    })?;
            }
        }
        Ok(length)
    }

    /// Encodes all counts and raw words in protocol order.
    ///
    /// # Errors
    /// Returns nested count, size, or output-allocation errors. No partial buffer
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let quest_count =
            u32::try_from(self.quests.len()).map_err(|_| QuestError::CountTooLarge {
                field: "quest POI lists",
                count: self.quests.len(),
                maximum: u32::MAX,
            })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(quest_count)?;
        for quest in &self.quests {
            writer.write_u32_le(quest.quest_id)?;
            let poi_count =
                u32::try_from(quest.pois.len()).map_err(|_| QuestError::CountTooLarge {
                    field: "quest POI records",
                    count: quest.pois.len(),
                    maximum: u32::MAX,
                })?;
            writer.write_u32_le(poi_count)?;
            for poi in &quest.pois {
                writer.write_u32_le(poi.id)?;
                writer.write_u32_le(poi.objective_id)?;
                writer.write_u32_le(poi.map_id)?;
                writer.write_u32_le(poi.area_id)?;
                writer.write_u32_le(poi.floor_id)?;
                writer.write_u32_le(poi.unknown1)?;
                writer.write_u32_le(poi.unknown2)?;
                let point_count =
                    u32::try_from(poi.points.len()).map_err(|_| QuestError::CountTooLarge {
                        field: "quest POI points",
                        count: poi.points.len(),
                        maximum: u32::MAX,
                    })?;
                writer.write_u32_le(point_count)?;
                for point in &poi.points {
                    writer.write_u32_le(point.x)?;
                    writer.write_u32_le(point.y)?;
                }
            }
        }
        Ok(writer.finish())
    }
}

fn decode_quest_pois(
    reader: &mut Reader<'_>,
    raw_poi_count: u32,
    remaining_quest_headers: usize,
) -> Result<Vec<QuestPoi>, QuestError> {
    let poi_count = usize::try_from(raw_poi_count).map_err(|_| QuestError::LengthOverflow {
        field: "quest POI record count conversion",
    })?;
    let poi_bytes = poi_count
        .checked_mul(32)
        .ok_or(QuestError::LengthOverflow {
            field: "quest POI records",
        })?;
    let needed =
        poi_bytes
            .checked_add(remaining_quest_headers)
            .ok_or(QuestError::LengthOverflow {
                field: "quest POI list minimum bytes",
            })?;
    let remaining = reader.remaining()?;
    if needed > remaining {
        return Err(QuestError::CountInfeasible {
            field: "quest POI records and remaining quest headers",
            count: poi_count,
            needed,
            remaining,
        });
    }
    let mut pois = Vec::new();
    pois.try_reserve_exact(poi_count)
        .map_err(|source| QuestError::Allocation { source })?;
    for poi_index in 0..poi_count {
        let remaining_pois = poi_count
            .checked_sub(poi_index)
            .and_then(|count| count.checked_sub(1))
            .and_then(|count| count.checked_mul(32))
            .ok_or(QuestError::LengthOverflow {
                field: "remaining quest POI record headers",
            })?;
        pois.push(decode_quest_poi(
            reader,
            remaining_pois,
            remaining_quest_headers,
        )?);
    }
    Ok(pois)
}

fn decode_quest_poi(
    reader: &mut Reader<'_>,
    remaining_poi_headers: usize,
    remaining_quest_headers: usize,
) -> Result<QuestPoi, QuestError> {
    let id = reader.read_u32_le()?;
    let objective_id = reader.read_u32_le()?;
    let map_id = reader.read_u32_le()?;
    let area_id = reader.read_u32_le()?;
    let floor_id = reader.read_u32_le()?;
    let unknown1 = reader.read_u32_le()?;
    let unknown2 = reader.read_u32_le()?;
    let raw_point_count = reader.read_u32_le()?;
    let point_count = usize::try_from(raw_point_count).map_err(|_| QuestError::LengthOverflow {
        field: "quest POI coordinate count conversion",
    })?;
    let point_bytes = point_count
        .checked_mul(8)
        .ok_or(QuestError::LengthOverflow {
            field: "quest POI coordinate pairs",
        })?;
    let needed = point_bytes
        .checked_add(remaining_poi_headers)
        .and_then(|length| length.checked_add(remaining_quest_headers))
        .ok_or(QuestError::LengthOverflow {
            field: "quest POI coordinate minimum bytes",
        })?;
    let remaining = reader.remaining()?;
    if needed > remaining {
        return Err(QuestError::CountInfeasible {
            field: "quest POI points and remaining records",
            count: point_count,
            needed,
            remaining,
        });
    }
    let mut points = Vec::new();
    points
        .try_reserve_exact(point_count)
        .map_err(|source| QuestError::Allocation { source })?;
    for _ in 0..point_count {
        points.push(QuestPoiPoint {
            x: reader.read_u32_le()?,
            y: reader.read_u32_le()?,
        });
    }
    Ok(QuestPoi {
        id,
        objective_id,
        map_id,
        area_id,
        floor_id,
        unknown1,
        unknown2,
        points,
    })
}
