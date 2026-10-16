//! Independently reviewed client opcode sets, not guessed shared prefixes.

/// Client movement body: packed mover GUID then `MovementInfo`, no counter/tail.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ClientMovementKind {
    /// `MSG_MOVE_START_BACKWARD` (00B6), also independently admitted S→C.
    StartBackward,
    /// `CMSG_MOVE_FALL_RESET` (02CA), including native packed GUID prefix.
    FallReset,
    /// `CMSG_MOVE_NOT_ACTIVE_MOVER` (02D1), native packed old-mover GUID.
    NotActiveMover,
    /// `CMSG_MOVE_SET_FLY` (0346), including native packed GUID prefix.
    SetFly,
    /// `CMSG_MOVE_CHNG_TRANSPORT` (038D), including packed mover GUID prefix.
    ChangeTransport,
}
impl ClientMovementKind {
    /// Exact client-header opcode, preserving its u32 width.
    #[must_use]
    pub const fn opcode(self) -> u32 {
        match self {
            Self::StartBackward => 0x00B6,
            Self::FallReset => 0x02CA,
            Self::NotActiveMover => 0x02D1,
            Self::SetFly => 0x0346,
            Self::ChangeTransport => 0x038D,
        }
    }
}

/// Client ACK: packed mover GUID, u32 counter and `MovementInfo`, no scalar tail.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ClientCounterAckKind {
    /// `CMSG_FORCE_MOVE_ROOT_ACK` (00E9).
    Root,
    /// `CMSG_FORCE_MOVE_UNROOT_ACK` (00EB).
    Unroot,
    /// `CMSG_MOVE_KNOCK_BACK_ACK` (00F0), native packed GUID, not full GUID.
    KnockBack,
    /// `CMSG_MOVE_GRAVITY_DISABLE_ACK` (04CF).
    DisableGravity,
    /// `CMSG_MOVE_GRAVITY_ENABLE_ACK` (04D1).
    EnableGravity,
}
impl ClientCounterAckKind {
    /// Exact client-header opcode.
    #[must_use]
    pub const fn opcode(self) -> u32 {
        match self {
            Self::Root => 0x00E9,
            Self::Unroot => 0x00EB,
            Self::KnockBack => 0x00F0,
            Self::DisableGravity => 0x04CF,
            Self::EnableGravity => 0x04D1,
        }
    }
}

/// Client ACK with packed GUID, counter, `MovementInfo` and one float-tail word.
///
/// Flag ACK tails use native float0/1, not integer Bool32. All parameter bits
/// remain lossless; matching flags or counters is application policy.
/// Pitch ACK045D retains its dedicated type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ClientScalarAckKind {
    /// `CMSG_FORCE_RUN_SPEED_CHANGE_ACK` (00E3).
    Run,
    /// `CMSG_FORCE_RUN_BACK_SPEED_CHANGE_ACK` (00E5).
    RunBack,
    /// `CMSG_FORCE_SWIM_SPEED_CHANGE_ACK` (00E7).
    Swim,
    /// `CMSG_MOVE_HOVER_ACK` (00F6), native packed GUID.
    Hover,
    /// `CMSG_MOVE_FEATHER_FALL_ACK` (02CF), native packed GUID.
    FeatherFall,
    /// `CMSG_MOVE_WATER_WALK_ACK` (02D0), native packed GUID.
    WaterWalk,
    /// `CMSG_FORCE_WALK_SPEED_CHANGE_ACK` (02DB).
    Walk,
    /// `CMSG_FORCE_SWIM_BACK_SPEED_CHANGE_ACK` (02DD).
    SwimBack,
    /// `CMSG_FORCE_TURN_RATE_CHANGE_ACK` (02DF).
    Turn,
    /// `CMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY_ACK` (0340).
    TransitionSwimFly,
    /// `CMSG_MOVE_SET_CAN_FLY_ACK` (0345), native packed GUID and float tail.
    CanFly,
    /// `CMSG_FORCE_FLIGHT_SPEED_CHANGE_ACK` (0382), native packed GUID.
    Flight,
    /// `CMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE_ACK` (0384), native packed GUID.
    FlightBack,
    /// `CMSG_MOVE_SET_COLLISION_HGT_ACK` (0517).
    CollisionHeight,
}
impl ClientScalarAckKind {
    /// Exact client-header opcode.
    #[must_use]
    pub const fn opcode(self) -> u32 {
        match self {
            Self::Run => 0x00E3,
            Self::RunBack => 0x00E5,
            Self::Swim => 0x00E7,
            Self::Hover => 0x00F6,
            Self::FeatherFall => 0x02CF,
            Self::WaterWalk => 0x02D0,
            Self::Walk => 0x02DB,
            Self::SwimBack => 0x02DD,
            Self::Turn => 0x02DF,
            Self::TransitionSwimFly => 0x0340,
            Self::CanFly => 0x0345,
            Self::Flight => 0x0382,
            Self::FlightBack => 0x0384,
            Self::CollisionHeight => 0x0517,
        }
    }
}
