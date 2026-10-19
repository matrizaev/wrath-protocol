//! Build-12340 world opcode catalog.
//!
//! This catalog owns names, aliases, numeric slots, direction evidence, and
//! implementation status. It does not imply that a catalog candidate is a
//! native client message. Payload dispatch remains owned by message features
//! and is completed by SPEC-068.

use self::catalog::{NULL_OPCODE_INFO, NUM_MSG_TYPES_INFO, TC9_CMSG_INFO, TC9_SMSG_INFO};
pub use self::error::OpcodeError;

mod catalog;
mod error;

/// Number of native-candidate slots in the hand-maintained catalog.
pub const NATIVE_OPCODE_COUNT: usize = 1_310;
/// Native catalog's first opcode value.
pub const FIRST_NATIVE_OPCODE: u16 = 0x0001;
/// Native catalog's final opcode value.
pub const LAST_NATIVE_OPCODE: u16 = 0x051E;
/// Null-opcode sentinel; not a packet.
pub const NULL_OPCODE: u16 = 0x0000;
/// `AzerothCore` handler-array bound; not a packet or client-opcode width limit.
pub const NUM_MSG_TYPES: u16 = 0x0521;
/// `TrinityCore` 9 client extension; excluded from the unmodified target.
pub const TC9_CMSG_PREPARE_FOR_REDIRECT: u16 = 0x051F;
/// `TrinityCore` 9 server extension; excluded from the unmodified target.
pub const TC9_SMSG_READY_FOR_REDIRECT: u16 = 0x0520;

/// Client-originated header opcode, retained at native `u32` width.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ClientOpcode(u32);

impl ClientOpcode {
    /// Retains any raw client-header value without narrowing it.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the exact raw `u32` header value.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl From<u32> for ClientOpcode {
    fn from(value: u32) -> Self {
        Self::new(value)
    }
}

/// Server-originated header opcode, retained at native `u16` width.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ServerOpcode(u16);

impl ServerOpcode {
    /// Retains any raw server-header value.
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    /// Returns the exact raw `u16` header value.
    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }
}

impl From<u16> for ServerOpcode {
    fn from(value: u16) -> Self {
        Self::new(value)
    }
}

/// Direction of a world packet on the wire.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum PacketDirection {
    /// Client to server.
    ClientToServer,
    /// Server to client.
    ServerToClient,
}

/// Evidence claim for one packet direction.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum DirectionClaim {
    /// Catalog provides no claim for this direction.
    NotIndicated,
    /// Opcode class indicates this direction; native admission is not implied.
    Catalogued,
    /// A reference candidate indicates this direction, but message-specific
    /// review is incomplete.
    CandidateUnreviewed,
    /// Available sources do not establish this direction.
    Unresolved,
    /// Available sources conflict about this direction.
    Disputed,
}

/// Directional evidence retained for one numeric catalog slot.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct DirectionEvidence {
    client_to_server: DirectionClaim,
    server_to_client: DirectionClaim,
}

impl DirectionEvidence {
    const CLIENT_TO_SERVER: Self = Self {
        client_to_server: DirectionClaim::Catalogued,
        server_to_client: DirectionClaim::NotIndicated,
    };
    const SERVER_TO_CLIENT: Self = Self {
        client_to_server: DirectionClaim::NotIndicated,
        server_to_client: DirectionClaim::Catalogued,
    };
    const BOTH_UNREVIEWED: Self = Self {
        client_to_server: DirectionClaim::CandidateUnreviewed,
        server_to_client: DirectionClaim::CandidateUnreviewed,
    };
    const CLIENT_TO_SERVER_UNREVIEWED: Self = Self {
        client_to_server: DirectionClaim::CandidateUnreviewed,
        server_to_client: DirectionClaim::Unresolved,
    };
    const UNRESOLVED: Self = Self {
        client_to_server: DirectionClaim::Unresolved,
        server_to_client: DirectionClaim::Unresolved,
    };
    const CLIENT_TO_SERVER_SERVER_DISPUTED: Self = Self {
        client_to_server: DirectionClaim::Catalogued,
        server_to_client: DirectionClaim::Disputed,
    };
    const NONE: Self = Self {
        client_to_server: DirectionClaim::NotIndicated,
        server_to_client: DirectionClaim::NotIndicated,
    };

    /// Returns the evidence claim for client-to-server traffic.
    pub const fn client_to_server(self) -> DirectionClaim {
        self.client_to_server
    }

    /// Returns the evidence claim for server-to-client traffic.
    pub const fn server_to_client(self) -> DirectionClaim {
        self.server_to_client
    }

    const fn claim(self, direction: PacketDirection) -> DirectionClaim {
        match direction {
            PacketDirection::ClientToServer => self.client_to_server,
            PacketDirection::ServerToClient => self.server_to_client,
        }
    }
}

/// Payload-codec/admission state for a catalog record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CodecStatus {
    /// Payload codec is implemented for reviewed direction(s).
    Implemented,
    /// Catalog entry exists, but payload codec is not implemented.
    Unimplemented,
    /// Catalog sentinel, not an admitted packet.
    Sentinel,
    /// Non-native extension excluded from this client target.
    ExcludedExtension,
}

/// Source-backed evidence state for a catalog record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum EvidenceStatus {
    /// Matching build-12340 declaration exists; native contract review remains
    /// owned by the message feature.
    LayoutCandidate,
    /// `AzerothCore` catalog entry has no matching gtker declaration.
    CatalogOnly,
    /// Bounded native endpoint review admits no body codec for this target.
    ///
    /// A reference candidate may still exist. This disposition is not payload
    /// coverage or proof of universal nonexistence; new native evidence reopens it.
    ReviewedCatalogOnly,
    /// Candidate payload exists, but each message direction needs review.
    DirectionReviewRequired,
    /// Known reference correction must be applied by the owning message codec.
    CorrectionRequired,
    /// At least one direction conflicts; disputed directions remain blocked.
    DirectionDisputed,
    /// No payload evidence applies to sentinel or extension records.
    NotApplicable,
}

/// Numeric client/server identity retained in typed errors.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum OpcodeValue {
    /// Client header carries an untruncated `u32` opcode.
    Client(ClientOpcode),
    /// Server header carries a `u16` opcode.
    Server(ServerOpcode),
}

/// Static metadata for one native candidate, sentinel, or excluded extension.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct OpcodeInfo {
    opcode: u16,
    canonical_name: &'static str,
    aliases: &'static [&'static str],
    direction: DirectionEvidence,
    codec_status: CodecStatus,
    evidence_status: EvidenceStatus,
}

impl OpcodeInfo {
    const fn native(
        opcode: u16,
        canonical_name: &'static str,
        direction: DirectionEvidence,
        evidence_status: EvidenceStatus,
    ) -> Self {
        Self::native_with_aliases(opcode, canonical_name, &[], direction, evidence_status)
    }

    const fn implemented(
        opcode: u16,
        canonical_name: &'static str,
        direction: DirectionEvidence,
        evidence_status: EvidenceStatus,
    ) -> Self {
        Self::implemented_with_aliases(opcode, canonical_name, &[], direction, evidence_status)
    }

    const fn implemented_with_aliases(
        opcode: u16,
        canonical_name: &'static str,
        aliases: &'static [&'static str],
        direction: DirectionEvidence,
        evidence_status: EvidenceStatus,
    ) -> Self {
        Self {
            opcode,
            canonical_name,
            aliases,
            direction,
            codec_status: CodecStatus::Implemented,
            evidence_status,
        }
    }

    const fn native_with_aliases(
        opcode: u16,
        canonical_name: &'static str,
        aliases: &'static [&'static str],
        direction: DirectionEvidence,
        evidence_status: EvidenceStatus,
    ) -> Self {
        Self {
            opcode,
            canonical_name,
            aliases,
            direction,
            codec_status: CodecStatus::Unimplemented,
            evidence_status,
        }
    }

    /// Returns this record's raw numeric slot.
    #[must_use]
    pub const fn opcode(&self) -> u16 {
        self.opcode
    }

    /// Returns the catalog's canonical name.
    #[must_use]
    pub const fn canonical_name(&self) -> &'static str {
        self.canonical_name
    }

    /// Returns alternate names for this same numeric slot.
    #[must_use]
    pub const fn aliases(&self) -> &'static [&'static str] {
        self.aliases
    }

    /// Returns directional source evidence, not native-message admission.
    pub const fn direction(&self) -> DirectionEvidence {
        self.direction
    }

    /// Returns payload-codec/admission status.
    pub const fn codec_status(&self) -> CodecStatus {
        self.codec_status
    }

    /// Returns source-layout and review status.
    pub const fn evidence_status(&self) -> EvidenceStatus {
        self.evidence_status
    }
}

/// Returns the 1,310 native-candidate entries in numeric order.
pub fn opcode_catalog() -> impl Iterator<Item = &'static OpcodeInfo> {
    catalog::iter()
}

/// Looks up a raw client-header value without narrowing it to `u16`.
///
/// The result may describe a sentinel or excluded extension. Use
/// [`resolve_client_opcode`] when a directional implemented codec is required.
#[must_use]
pub fn opcode_info(opcode: u32) -> Option<&'static OpcodeInfo> {
    match opcode {
        0x0000 => Some(&NULL_OPCODE_INFO),
        0x051F => Some(&TC9_CMSG_INFO),
        0x0520 => Some(&TC9_SMSG_INFO),
        0x0521 => Some(&NUM_MSG_TYPES_INFO),
        _ => {
            let index = opcode.checked_sub(u32::from(FIRST_NATIVE_OPCODE))?;
            let index = usize::try_from(index).ok()?;
            catalog::get(index)
        }
    }
}

/// Resolves a client opcode to metadata only when catalog direction is
/// established and its payload codec is implemented. This is not native
/// admission proof or typed payload dispatch.
///
/// # Errors
///
/// Returns [`OpcodeError`] for unknown, unimplemented, excluded, sentinel,
/// wrong-direction, unresolved, or disputed values.
pub fn resolve_client_opcode(opcode: ClientOpcode) -> Result<&'static OpcodeInfo, OpcodeError> {
    resolve_opcode(
        OpcodeValue::Client(opcode),
        opcode.value(),
        PacketDirection::ClientToServer,
    )
}

/// Resolves a server opcode to metadata only when catalog direction is
/// established and its payload codec is implemented. This is not native
/// admission proof or typed payload dispatch.
///
/// # Errors
///
/// Returns [`OpcodeError`] for unknown, unimplemented, excluded, sentinel,
/// wrong-direction, unresolved, or disputed values.
pub fn resolve_server_opcode(opcode: ServerOpcode) -> Result<&'static OpcodeInfo, OpcodeError> {
    resolve_opcode(
        OpcodeValue::Server(opcode),
        u32::from(opcode.value()),
        PacketDirection::ServerToClient,
    )
}

fn resolve_opcode(
    value: OpcodeValue,
    raw_opcode: u32,
    direction: PacketDirection,
) -> Result<&'static OpcodeInfo, OpcodeError> {
    let info = opcode_info(raw_opcode).ok_or(OpcodeError::UnknownOpcode {
        opcode: value,
        direction,
    })?;

    match info.codec_status {
        CodecStatus::Sentinel => {
            return Err(OpcodeError::Sentinel {
                opcode: value,
                canonical_name: info.canonical_name,
                direction,
            });
        }
        CodecStatus::ExcludedExtension => {
            return Err(OpcodeError::ExcludedExtension {
                opcode: value,
                canonical_name: info.canonical_name,
                direction,
            });
        }
        CodecStatus::Implemented | CodecStatus::Unimplemented => {}
    }

    match info.direction.claim(direction) {
        DirectionClaim::Catalogued => {}
        DirectionClaim::CandidateUnreviewed | DirectionClaim::Unresolved => {
            return Err(OpcodeError::DirectionUnresolved {
                opcode: value,
                canonical_name: info.canonical_name,
                direction,
            });
        }
        DirectionClaim::Disputed => {
            return Err(OpcodeError::DirectionDisputed {
                opcode: value,
                canonical_name: info.canonical_name,
                direction,
            });
        }
        DirectionClaim::NotIndicated => {
            return Err(OpcodeError::WrongDirection {
                opcode: value,
                canonical_name: info.canonical_name,
                direction,
                evidence: info.direction,
            });
        }
    }

    match info.codec_status {
        CodecStatus::Implemented => Ok(info),
        CodecStatus::Unimplemented => Err(OpcodeError::KnownUnimplemented {
            opcode: value,
            canonical_name: info.canonical_name,
            direction,
        }),
        CodecStatus::Sentinel | CodecStatus::ExcludedExtension => Err(OpcodeError::UnknownOpcode {
            opcode: value,
            direction,
        }),
    }
}
