//! Separately reviewed server opcodes sharing exact body layouts.

/// Counter-only server command, always packed GUID then u32 counter.
///
/// Swim/fly transition commands033E/033F retain their dedicated types.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ServerCounterKind {
    /// `SMSG_MOVE_WATER_WALK` (00DE).
    WaterWalk,
    /// `SMSG_MOVE_LAND_WALK` (00DF).
    LandWalk,
    /// `SMSG_FORCE_MOVE_ROOT` (00E8).
    Root,
    /// `SMSG_FORCE_MOVE_UNROOT` (00EA).
    Unroot,
    /// `SMSG_MOVE_FEATHER_FALL` (00F2).
    FeatherFall,
    /// `SMSG_MOVE_NORMAL_FALL` (00F3).
    NormalFall,
    /// `SMSG_MOVE_SET_HOVER` (00F4).
    SetHover,
    /// `SMSG_MOVE_UNSET_HOVER` (00F5).
    UnsetHover,
    /// `SMSG_MOVE_SET_CAN_FLY` (0343).
    SetCanFly,
    /// `SMSG_MOVE_UNSET_CAN_FLY` (0344).
    UnsetCanFly,
    /// `SMSG_MOVE_GRAVITY_DISABLE` (04CE).
    DisableGravity,
    /// `SMSG_MOVE_GRAVITY_ENABLE` (04D0).
    EnableGravity,
}
impl ServerCounterKind {
    /// Exact server-header opcode, not an on-wire bitmask.
    #[must_use]
    pub const fn opcode(self) -> u16 {
        match self {
            Self::WaterWalk => 0x00DE,
            Self::LandWalk => 0x00DF,
            Self::Root => 0x00E8,
            Self::Unroot => 0x00EA,
            Self::FeatherFall => 0x00F2,
            Self::NormalFall => 0x00F3,
            Self::SetHover => 0x00F4,
            Self::UnsetHover => 0x00F5,
            Self::SetCanFly => 0x0343,
            Self::UnsetCanFly => 0x0344,
            Self::DisableGravity => 0x04CE,
            Self::EnableGravity => 0x04D0,
        }
    }
}

/// Server command carrying packed GUID, u32 counter and one float word.
///
/// Run-speed command00E2 has a distinct layout and a dedicated type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ServerRateKind {
    /// `SMSG_FORCE_RUN_BACK_SPEED_CHANGE` (00E4).
    RunBack,
    /// `SMSG_FORCE_SWIM_SPEED_CHANGE` (00E6).
    Swim,
    /// `SMSG_FORCE_WALK_SPEED_CHANGE` (02DA).
    Walk,
    /// `SMSG_FORCE_SWIM_BACK_SPEED_CHANGE` (02DC).
    SwimBack,
    /// `SMSG_FORCE_TURN_RATE_CHANGE` (02DE).
    Turn,
    /// `SMSG_FORCE_FLIGHT_SPEED_CHANGE` (0381).
    Flight,
    /// `SMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE` (0383).
    FlightBack,
    /// `SMSG_FORCE_PITCH_RATE_CHANGE` (045C).
    Pitch,
    /// `SMSG_MOVE_SET_COLLISION_HGT` (0516).
    CollisionHeight,
}
impl ServerRateKind {
    /// Exact server-header opcode.
    #[must_use]
    pub const fn opcode(self) -> u16 {
        match self {
            Self::RunBack => 0x00E4,
            Self::Swim => 0x00E6,
            Self::Walk => 0x02DA,
            Self::SwimBack => 0x02DC,
            Self::Turn => 0x02DE,
            Self::Flight => 0x0381,
            Self::FlightBack => 0x0383,
            Self::Pitch => 0x045C,
            Self::CollisionHeight => 0x0516,
        }
    }
}

/// Server movement update carrying packed mover GUID and `MovementInfo` only.
///
/// Each opcode has independently reviewed native registration and parsing.
/// No counter, scalar or boolean tail; flags need not match the opcode name.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ServerMovementKind {
    /// `MSG_MOVE_START_BACKWARD` (00B6), also independently admitted C→S.
    StartBackward,
    /// `MSG_MOVE_TOGGLE_COLLISION_CHEAT` (00D9), native S→C only.
    ToggleCollision,
    /// `MSG_MOVE_ROOT` (00EC), including native outer packed GUID.
    Root,
    /// `MSG_MOVE_UNROOT` (00ED), including native outer packed GUID.
    Unroot,
    /// `MSG_MOVE_HOVER` (00F7), native S→C only.
    Hover,
    /// `MSG_MOVE_FEATHER_FALL` (02B0).
    FeatherFall,
    /// `MSG_MOVE_WATER_WALK` (02B1), native S→C only.
    WaterWalk,
    /// `MSG_MOVE_START_SWIM_CHEAT` (0341), native S→C only.
    StartSwimCheat,
    /// `MSG_MOVE_STOP_SWIM_CHEAT` (0342), native S→C only.
    StopSwimCheat,
    /// `MSG_MOVE_UPDATE_CAN_FLY` (03AD).
    UpdateCanFly,
    /// `MSG_MOVE_GRAVITY_CHNG` (04D2).
    GravityChange,
}
impl ServerMovementKind {
    /// Exact server-header opcode.
    #[must_use]
    pub const fn opcode(self) -> u16 {
        match self {
            Self::StartBackward => 0x00B6,
            Self::ToggleCollision => 0x00D9,
            Self::Root => 0x00EC,
            Self::Unroot => 0x00ED,
            Self::Hover => 0x00F7,
            Self::FeatherFall => 0x02B0,
            Self::WaterWalk => 0x02B1,
            Self::StartSwimCheat => 0x0341,
            Self::StopSwimCheat => 0x0342,
            Self::UpdateCanFly => 0x03AD,
            Self::GravityChange => 0x04D2,
        }
    }
}

/// Server broadcast carrying packed GUID, `MovementInfo` and one float word.
///
/// Unlike forced commands, these have no counter. Collision update0518 retains
/// its dedicated type. No client direction is inferred from `MSG` names.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum ServerRateUpdateKind {
    /// `MSG_MOVE_SET_RUN_SPEED` (00CD).
    Run,
    /// `MSG_MOVE_SET_RUN_BACK_SPEED` (00CF).
    RunBack,
    /// `MSG_MOVE_SET_WALK_SPEED` (00D1).
    Walk,
    /// `MSG_MOVE_SET_SWIM_SPEED` (00D3).
    Swim,
    /// `MSG_MOVE_SET_SWIM_BACK_SPEED` (00D5).
    SwimBack,
    /// `MSG_MOVE_SET_TURN_RATE` (00D8).
    Turn,
    /// `MSG_MOVE_SET_FLIGHT_SPEED` (037E).
    Flight,
    /// `MSG_MOVE_SET_FLIGHT_BACK_SPEED` (0380).
    FlightBack,
    /// `MSG_MOVE_SET_PITCH_RATE` (045B).
    Pitch,
}
impl ServerRateUpdateKind {
    /// Exact server-header opcode.
    #[must_use]
    pub const fn opcode(self) -> u16 {
        match self {
            Self::Run => 0x00CD,
            Self::RunBack => 0x00CF,
            Self::Walk => 0x00D1,
            Self::Swim => 0x00D3,
            Self::SwimBack => 0x00D5,
            Self::Turn => 0x00D8,
            Self::Flight => 0x037E,
            Self::FlightBack => 0x0380,
            Self::Pitch => 0x045B,
        }
    }
}
