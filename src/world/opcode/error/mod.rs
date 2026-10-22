use thiserror::Error;

use super::{DirectionEvidence, OpcodeValue, PacketDirection};

/// Failure while resolving a public world opcode codec for a requested direction.
///
/// Successful resolution establishes that a public payload codec exists for
/// the catalogued direction; it does not prove native admission or typed
/// payload dispatch.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum OpcodeError {
    /// Raw value is absent from the build-12340 catalog.
    #[error("unknown world opcode {opcode:?} requested for {direction:?}")]
    UnknownOpcode {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Requested wire direction.
        direction: PacketDirection,
    },
    /// Catalog knows opcode, but payload codec is not implemented.
    #[error("{canonical_name} ({opcode:?}) has no implemented codec for {direction:?}")]
    KnownUnimplemented {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Canonical catalog name.
        canonical_name: &'static str,
        /// Requested wire direction.
        direction: PacketDirection,
    },
    /// Catalog does not establish requested direction.
    #[error("direction for {canonical_name} ({opcode:?}) is unresolved for {direction:?}")]
    DirectionUnresolved {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Canonical catalog name.
        canonical_name: &'static str,
        /// Requested wire direction.
        direction: PacketDirection,
    },
    /// Sources conflict about whether opcode travels in requested direction.
    #[error("direction for {canonical_name} ({opcode:?}) is disputed for {direction:?}")]
    DirectionDisputed {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Canonical catalog name.
        canonical_name: &'static str,
        /// Requested wire direction.
        direction: PacketDirection,
    },
    /// Catalog direction claim does not include requested direction.
    #[error("{canonical_name} ({opcode:?}) has no catalog direction claim for {direction:?}")]
    WrongDirection {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Canonical catalog name.
        canonical_name: &'static str,
        /// Requested wire direction.
        direction: PacketDirection,
        /// Direction claims retained by the catalog.
        evidence: DirectionEvidence,
    },
    /// Value is a non-native extension excluded from build 12340.
    #[error("{canonical_name} ({opcode:?}) is excluded for {direction:?}")]
    ExcludedExtension {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Extension name.
        canonical_name: &'static str,
        /// Requested wire direction.
        direction: PacketDirection,
    },
    /// Value is a catalog sentinel, not a packet opcode.
    #[error("{canonical_name} ({opcode:?}) is a sentinel for {direction:?}")]
    Sentinel {
        /// Original opcode and its client/server wire width.
        opcode: OpcodeValue,
        /// Sentinel name.
        canonical_name: &'static str,
        /// Requested wire direction.
        direction: PacketDirection,
    },
}
