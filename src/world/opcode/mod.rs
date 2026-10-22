//! Build-12340 world opcode catalog.
//!
//! This catalog owns names, aliases, numeric slots, direction evidence, and
//! implementation status. It does not imply that a catalog candidate is a
//! native client message. Payload dispatch remains owned by message features
//! and is completed by SPEC-068.

pub use self::error::OpcodeError;

mod catalog;
mod error;

/// Number of native-candidate slots in the hand-maintained catalog.
pub const NATIVE_OPCODE_COUNT: usize = 1_310;
/// Native catalog's first opcode value.
pub const FIRST_NATIVE_OPCODE: u16 = 0x0001;
/// Native catalog's final opcode value.
pub const LAST_NATIVE_OPCODE: u16 = 0x051E;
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
    const SERVER_TO_CLIENT_CLIENT_UNRESOLVED: Self = Self {
        client_to_server: DirectionClaim::Unresolved,
        server_to_client: DirectionClaim::Catalogued,
    };
    const UNRESOLVED: Self = Self {
        client_to_server: DirectionClaim::Unresolved,
        server_to_client: DirectionClaim::Unresolved,
    };
    const CLIENT_TO_SERVER_SERVER_DISPUTED: Self = Self {
        client_to_server: DirectionClaim::Catalogued,
        server_to_client: DirectionClaim::Disputed,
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

/// Payload-codec availability for a catalog record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CodecStatus {
    /// A public payload codec exists for the catalogued direction(s).
    ///
    /// Codec implementations require native-disassembly evidence for direction
    /// and body layout, subject to the active-handler empty-body rule and any
    /// approved bounded exception. This status carries no evidence-maturity
    /// metadata.
    Implemented,
    /// Catalog entry exists, but payload codec is not implemented.
    Unimplemented,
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

/// Static metadata for one opcode catalog entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct OpcodeInfo {
    opcode: u16,
    canonical_name: &'static str,
    aliases: &'static [&'static str],
    direction: DirectionEvidence,
    codec_status: CodecStatus,
}

impl OpcodeInfo {
    const fn native(
        opcode: u16,
        canonical_name: &'static str,
        direction: DirectionEvidence,
    ) -> Self {
        Self::native_with_aliases(opcode, canonical_name, &[], direction)
    }

    const fn implemented(
        opcode: u16,
        canonical_name: &'static str,
        direction: DirectionEvidence,
    ) -> Self {
        Self::implemented_with_aliases(opcode, canonical_name, &[], direction)
    }

    const fn implemented_with_aliases(
        opcode: u16,
        canonical_name: &'static str,
        aliases: &'static [&'static str],
        direction: DirectionEvidence,
    ) -> Self {
        Self {
            opcode,
            canonical_name,
            aliases,
            direction,
            codec_status: CodecStatus::Implemented,
        }
    }

    const fn native_with_aliases(
        opcode: u16,
        canonical_name: &'static str,
        aliases: &'static [&'static str],
        direction: DirectionEvidence,
    ) -> Self {
        Self {
            opcode,
            canonical_name,
            aliases,
            direction,
            codec_status: CodecStatus::Unimplemented,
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

    /// Returns catalogued direction claims, not native-message admission.
    pub const fn direction(&self) -> DirectionEvidence {
        self.direction
    }

    /// Returns payload-codec availability for the catalogued direction(s).
    pub const fn codec_status(&self) -> CodecStatus {
        self.codec_status
    }
}

/// Returns the 1,310 native-candidate entries in numeric order.
pub fn opcode_catalog() -> impl Iterator<Item = &'static OpcodeInfo> {
    catalog::iter()
}

/// Looks up a raw client-header value without narrowing it to `u16`.
///
/// Values outside the build-12340 runtime catalog return `None`. Use
/// [`resolve_client_opcode`] when a directional implemented codec is required.
#[must_use]
pub fn opcode_info(opcode: u32) -> Option<&'static OpcodeInfo> {
    let index = opcode.checked_sub(u32::from(FIRST_NATIVE_OPCODE))?;
    let index = usize::try_from(index).ok()?;
    catalog::get(index)
}

/// Resolves a client opcode to metadata when catalog direction is established
/// and a public payload codec exists. This is not native-admission proof or
/// typed payload dispatch.
///
/// # Errors
///
/// Returns [`OpcodeError`] for unknown, unimplemented, wrong-direction,
/// unresolved, or disputed values.
pub fn resolve_client_opcode(opcode: ClientOpcode) -> Result<&'static OpcodeInfo, OpcodeError> {
    resolve_opcode(
        OpcodeValue::Client(opcode),
        opcode.value(),
        PacketDirection::ClientToServer,
    )
}

/// Resolves a server opcode to metadata when catalog direction is established
/// and a public payload codec exists. This is not native-admission proof or
/// typed payload dispatch.
///
/// # Errors
///
/// Returns [`OpcodeError`] for unknown, unimplemented, wrong-direction,
/// unresolved, or disputed values.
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
    }
}
