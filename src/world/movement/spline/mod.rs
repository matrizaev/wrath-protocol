//! Monster-move spline records, not create-object spline state or route execution.

pub use self::error::SplineError;
pub use self::offset::PackedOffset;
pub use self::path::SplinePath;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

mod error;
mod offset;
mod path;

/// Independent animation tail before duration; five bytes when selected.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SplineAnimation {
    /// Raw animation identifier (u8, not u32).
    pub id: u8,
    /// Integer milliseconds; high-bit words retained, not converted to float.
    pub start_time_bits: u32,
}
/// Independent parabolic tail after duration; eight bytes when selected.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SplineParabolic {
    /// Lossless acceleration word, including nonfinite values.
    pub acceleration: F32Bits,
    /// Integer milliseconds; signed storage can be observed through raw bits.
    pub start_time_bits: u32,
}
/// Validated moving spline data; raw flags with coupled independent tails/path.
///
/// Order: flags:u32, animation?:5, duration:u32, parabolic?:8, counted path.
/// Unknown flags/timing/float words retained. Neither cyclic execution rules nor
/// oracle setter restrictions are wire validation. STOP has no such record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MovingSpline {
    flags: u32,
    animation: Option<SplineAnimation>,
    duration: u32,
    parabolic: Option<SplineParabolic>,
    path: SplinePath,
}
impl MovingSpline {
    /// Animation selection bit; `ENTER_CYCLE`00100000 is unrelated.
    pub const ANIMATION: u32 = 0x0020_0000;
    /// Parabolic tail selection bit, independent of animation.
    pub const PARABOLIC: u32 = 0x0000_0800;
    /// Flying smooth-path selector.
    pub const FLYING: u32 = 0x0000_2000;
    /// `CatmullRom` smooth-path selector; either smooth bit suffices.
    pub const CATMULLROM: u32 = 0x0004_0000;
    /// Validates flag/payload presence once, without gameplay restrictions.
    /// # Errors
    /// Rejects mismatched animation, parabolic or path mode.
    pub fn try_new(
        flags: u32,
        animation: Option<SplineAnimation>,
        duration: u32,
        parabolic: Option<SplineParabolic>,
        path: SplinePath,
    ) -> Result<Self, SplineError> {
        for (selected, present, section) in [
            (
                flags & Self::ANIMATION != 0,
                animation.is_some(),
                "animation",
            ),
            (
                flags & Self::PARABOLIC != 0,
                parabolic.is_some(),
                "parabolic",
            ),
            (
                flags & (Self::FLYING | Self::CATMULLROM) != 0,
                path.is_full(),
                "path mode",
            ),
        ] {
            if selected != present {
                return Err(SplineError::Presence { flags, section });
            }
        }
        Ok(Self {
            flags,
            animation,
            duration,
            parabolic,
            path,
        })
    }
    /// Complete raw flag word.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }
    /// Optional animation record.
    #[must_use]
    pub const fn animation(&self) -> Option<SplineAnimation> {
        self.animation
    }
    /// Raw duration milliseconds.
    #[must_use]
    pub const fn duration(&self) -> u32 {
        self.duration
    }
    /// Optional parabolic record.
    #[must_use]
    pub const fn parabolic(&self) -> Option<SplineParabolic> {
        self.parabolic
    }
    /// Counted path, without application reconstruction.
    #[must_use]
    pub const fn path(&self) -> &SplinePath {
        &self.path
    }
    /// Exact encoded length, including flags, selected tails and path count.
    /// # Errors
    /// Returns host length overflow.
    pub fn encoded_len(&self) -> Result<usize, SplineError> {
        let prefix: usize = 8;
        prefix
            .checked_add(if self.animation.is_some() { 5 } else { 0 })
            .and_then(|n| n.checked_add(if self.parabolic.is_some() { 8 } else { 0 }))
            .and_then(|n| n.checked_add(self.path.encoded_len()))
            .ok_or(SplineError::CountOverflow)
    }
    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, SplineError> {
        let flags = reader.read_u32_le()?;
        let animation = if flags & Self::ANIMATION != 0 {
            Some(SplineAnimation {
                id: reader.read_u8()?,
                start_time_bits: reader.read_u32_le()?,
            })
        } else {
            None
        };
        let duration = reader.read_u32_le()?;
        let parabolic = if flags & Self::PARABOLIC != 0 {
            Some(SplineParabolic {
                acceleration: F32Bits::from_bits(reader.read_u32_le()?),
                start_time_bits: reader.read_u32_le()?,
            })
        } else {
            None
        };
        let path = SplinePath::read(reader, flags & (Self::FLYING | Self::CATMULLROM) != 0)?;
        Ok(Self {
            flags,
            animation,
            duration,
            parabolic,
            path,
        })
    }
    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), SplineError> {
        writer.write_u32_le(self.flags)?;
        if let Some(animation) = self.animation {
            writer.write_u8(animation.id)?;
            writer.write_u32_le(animation.start_time_bits)?;
        }
        writer.write_u32_le(self.duration)?;
        if let Some(parabolic) = self.parabolic {
            writer.write_u32_le(parabolic.acceleration.bits())?;
            writer.write_u32_le(parabolic.start_time_bits)?;
        }
        self.path.write(writer)
    }
}
