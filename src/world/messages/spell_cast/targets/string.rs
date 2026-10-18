//! Lossless native target buffer; no text interpretation.

/// Fixed-width native spell target-string buffer.
///
/// `SpellPutCastTargets` writes all 128 bytes when target-mask bit `0x2000` is
/// set. Bytes remain uninterpreted: no NUL, UTF-8, or padding rule is imposed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SpellTargetString([u8; Self::LEN]);

impl SpellTargetString {
    /// Native buffer width in bytes.
    pub const LEN: usize = 128;

    /// Constructs a target buffer from all native wire bytes.
    pub const fn new(bytes: [u8; Self::LEN]) -> Self {
        Self(bytes)
    }

    /// Borrows all 128 raw bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; Self::LEN] {
        &self.0
    }
}

impl AsRef<[u8; SpellTargetString::LEN]> for SpellTargetString {
    fn as_ref(&self) -> &[u8; SpellTargetString::LEN] {
        self.as_bytes()
    }
}
