/// Server spline speed/rate opcode; each carries packed GUID then one float word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
#[repr(u16)]
pub enum SplineRateKind {
    /// `SMSG_SPLINE_SET_RUN_SPEED`.
    Run = 0x02FE,
    /// `SMSG_SPLINE_SET_RUN_BACK_SPEED`.
    RunBack = 0x02FF,
    /// `SMSG_SPLINE_SET_SWIM_SPEED`.
    Swim = 0x0300,
    /// `SMSG_SPLINE_SET_WALK_SPEED`.
    Walk = 0x0301,
    /// `SMSG_SPLINE_SET_SWIM_BACK_SPEED`.
    SwimBack = 0x0302,
    /// `SMSG_SPLINE_SET_TURN_RATE`.
    Turn = 0x0303,
    /// `SMSG_SPLINE_SET_FLIGHT_SPEED`.
    Flight = 0x0385,
    /// `SMSG_SPLINE_SET_FLIGHT_BACK_SPEED`.
    FlightBack = 0x0386,
    /// `SMSG_SPLINE_SET_PITCH_RATE` (absent from pinned `wow_messages`).
    Pitch = 0x045E,
}
impl SplineRateKind {
    /// Server-originated numeric opcode.
    #[must_use]
    pub const fn opcode(self) -> u16 {
        self as u16
    }
}

/// Server spline mode/state opcode; each body is only one packed GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
#[repr(u16)]
pub enum SplineStateKind {
    /// `SMSG_SPLINE_MOVE_UNROOT`.
    Unroot = 0x0304,
    /// `SMSG_SPLINE_MOVE_FEATHER_FALL`.
    FeatherFall = 0x0305,
    /// `SMSG_SPLINE_MOVE_NORMAL_FALL`.
    NormalFall = 0x0306,
    /// `SMSG_SPLINE_MOVE_SET_HOVER`.
    SetHover = 0x0307,
    /// `SMSG_SPLINE_MOVE_UNSET_HOVER`.
    UnsetHover = 0x0308,
    /// `SMSG_SPLINE_MOVE_WATER_WALK`.
    WaterWalk = 0x0309,
    /// `SMSG_SPLINE_MOVE_LAND_WALK`.
    LandWalk = 0x030A,
    /// `SMSG_SPLINE_MOVE_START_SWIM`.
    StartSwim = 0x030B,
    /// `SMSG_SPLINE_MOVE_STOP_SWIM`.
    StopSwim = 0x030C,
    /// `SMSG_SPLINE_MOVE_SET_RUN_MODE`.
    Run = 0x030D,
    /// `SMSG_SPLINE_MOVE_SET_WALK_MODE`.
    Walk = 0x030E,
    /// `SMSG_SPLINE_MOVE_ROOT`; native GUID is packed, not full-width.
    Root = 0x031A,
    /// `SMSG_SPLINE_MOVE_SET_FLYING`.
    SetFlying = 0x0422,
    /// `SMSG_SPLINE_MOVE_UNSET_FLYING`.
    UnsetFlying = 0x0423,
    /// `SMSG_SPLINE_MOVE_GRAVITY_DISABLE`.
    GravityDisable = 0x04D3,
    /// `SMSG_SPLINE_MOVE_GRAVITY_ENABLE`.
    GravityEnable = 0x04D4,
}
impl SplineStateKind {
    /// Server-originated numeric opcode.
    #[must_use]
    pub const fn opcode(self) -> u16 {
        self as u16
    }
}
