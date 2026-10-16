/// Raw signed seat identifier carried as one wire octet.
///
/// Every `i8` value is representable, including `-128` (`0x80`) and `-1`
/// (`0xFF`). No seat-availability policy is encoded here.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct VehicleSeat(i8);

impl VehicleSeat {
    /// Retains a signed seat octet without gameplay validation.
    pub const fn new(value: i8) -> Self {
        Self(value)
    }

    /// Returns the exact signed interpretation of the wire octet.
    #[must_use]
    pub const fn value(self) -> i8 {
        self.0
    }
}

impl From<i8> for VehicleSeat {
    fn from(value: i8) -> Self {
        Self::new(value)
    }
}

impl From<VehicleSeat> for i8 {
    fn from(value: VehicleSeat) -> Self {
        value.value()
    }
}
