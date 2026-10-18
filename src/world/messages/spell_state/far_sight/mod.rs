//! `CMSG_FAR_SIGHT` (C→S, opcode `0x027A`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw far-sight operation byte; unknown operation values remain representable.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct FarSightOperation(u8);

impl FarSightOperation {
    /// Constructs operation without enum validation.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns raw operation byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// Client far-sight control request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgFarSight {
    operation: FarSightOperation,
}

impl CmsgFarSight {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x027A;

    /// Constructs request.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(operation: FarSightOperation) -> Result<Self, SpellStateError> {
        Ok(Self { operation })
    }

    /// Returns operation byte.
    pub const fn operation(self) -> FarSightOperation {
        self.operation
    }

    /// Decodes exact one-byte body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let operation = FarSightOperation::new(reader.read_u8()?);
        reader.finish()?;
        Self::try_new(operation)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(1)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.operation.value())?;
        Ok(writer.finish())
    }
}
