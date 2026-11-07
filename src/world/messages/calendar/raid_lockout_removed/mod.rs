//! `SMSG_CALENDAR_RAID_LOCKOUT_REMOVED` (S→C, opcode `0x043F`).

use super::{CalendarError, CalendarLockoutDetails, CalendarRemovedLockout};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarInstanceId, CalendarMapId};

/// Lockout-removal response with a validated signed-map conditional branch.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarRaidLockoutRemoved {
    /// Map ID and branch-specific lockout details.
    pub lockout: CalendarRemovedLockout,
}

impl SmsgCalendarRaidLockoutRemoved {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x043F;

    /// Decodes map ID and its native conditional lockout suffix.
    ///
    /// Negative maps carry no suffix; nonnegative maps carry difficulty,
    /// reset duration, and full instance ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let map_id = CalendarMapId::new(reader.read_i32_le()?);
        let lockout = if map_id.value() < 0 {
            CalendarRemovedLockout::without_details(map_id)?
        } else {
            CalendarRemovedLockout::with_details(
                map_id,
                CalendarLockoutDetails {
                    difficulty: reader.read_u32_le()?,
                    reset_duration: reader.read_u32_le()?,
                    instance_id: CalendarInstanceId::new(reader.read_u64_le()?),
                },
            )?
        };
        Ok(Self { lockout })
    }

    /// Returns the exact body length for the already-validated map branch.
    ///
    /// # Errors
    /// This method currently has no failure case; result type matches calendar
    /// body length APIs.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(if self.lockout.details().is_some() {
            20
        } else {
            4
        })
    }

    /// Encodes the native signed-map branch.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_i32_le(self.lockout.map_id().value())?;
        if let Some(lockout) = self.lockout.details() {
            writer.write_u32_le(lockout.difficulty)?;
            writer.write_u32_le(lockout.reset_duration)?;
            writer.write_u64_le(lockout.instance_id.value())?;
        }
        Ok(writer.finish())
    }
}
