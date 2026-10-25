use super::PrimitiveError;
use crate::codec::reader::Reader;

/// Raw calendar event identifier; distinct from a character [`Guid`](crate::types::Guid).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarEventId(u64);

impl CalendarEventId {
    /// Constructs an event ID without applying application-level validity rules.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the complete wire value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Raw calendar invitation identifier; not a packed character GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarInviteId(u64);

impl CalendarInviteId {
    /// Constructs an invitation ID without applying application-level rules.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the complete wire value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Raw instance identifier carried by calendar lockout records.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarInstanceId(u64);

impl CalendarInstanceId {
    /// Constructs an instance ID without applying application-level rules.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the complete wire value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Signed raw map identifier used only by the `0x043F` calendar lockout-removal body.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarMapId(i32);

impl CalendarMapId {
    /// Constructs a map ID while preserving its signed wire interpretation.
    pub const fn new(value: i32) -> Self {
        Self(value)
    }

    /// Returns the signed wire value.
    #[must_use]
    pub const fn value(self) -> i32 {
        self.0
    }
}

/// Raw packed Wrath calendar word with lossless unspecified components.
///
/// Component fields occupy bits 0..28 and 29..30; bit 31 is retained but is
/// not interpreted by this representation. All-ones component values mean
/// unspecified. No Gregorian, weekday, timezone, or host-date validation occurs.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PackedCalendarTime(u32);

impl PackedCalendarTime {
    /// Constructs a calendar word without filtering any raw bit pattern.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns the complete raw 32-bit word, including unnamed and high bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Decodes exactly one little-endian calendar word.
    ///
    /// # Errors
    ///
    /// Returns [`PrimitiveError::Read`] for truncation or trailing bytes.
    pub fn decode_le(input: &[u8]) -> Result<Self, PrimitiveError> {
        let mut reader = Reader::new(input);
        let value = Self::from_bits(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns the exact four-byte little-endian word.
    #[must_use]
    pub const fn to_le_bytes(self) -> [u8; 4] {
        self.0.to_le_bytes()
    }

    /// Returns minute bits 0..5, or `None` for all-ones (63).
    #[must_use]
    pub const fn minutes(self) -> Option<u8> {
        component(self.0, 0x3F, 0, 0x3F)
    }

    /// Returns hour bits 6..10, or `None` for all-ones (31).
    #[must_use]
    pub const fn hours(self) -> Option<u8> {
        component(self.0, 0x1F, 6, 0x1F)
    }

    /// Returns weekday bits 11..13, or `None` for all-ones (7).
    #[must_use]
    pub const fn weekday(self) -> Option<u8> {
        component(self.0, 0x07, 11, 0x07)
    }

    /// Returns the zero-based day-index bits 14..19, or `None` for 63.
    #[must_use]
    pub const fn day_index(self) -> Option<u8> {
        component(self.0, 0x3F, 14, 0x3F)
    }

    /// Returns the zero-based month-index bits 20..23, or `None` for 15.
    #[must_use]
    pub const fn month_index(self) -> Option<u8> {
        component(self.0, 0x0F, 20, 0x0F)
    }

    /// Returns the five-bit year offset, or `None` for 31.
    #[must_use]
    pub const fn year_offset(self) -> Option<u8> {
        component(self.0, 0x1F, 24, 0x1F)
    }

    /// Returns unnamed bits 29..30, or `None` for all-ones (3).
    #[must_use]
    pub const fn unknown_component(self) -> Option<u8> {
        component(self.0, 0x03, 29, 0x03)
    }
}

const fn component(bits: u32, mask: u32, shift: u32, unspecified: u32) -> Option<u8> {
    let value = (bits >> shift) & mask;
    if value == unspecified {
        None
    } else {
        let [low, _, _, _] = value.to_le_bytes();
        Some(low)
    }
}
