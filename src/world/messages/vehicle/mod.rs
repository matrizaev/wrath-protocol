//! Reviewed build-12340 vehicle and vehicle-record message bodies.
//!
//! CMSG/SMSG direction and opcode identity remain explicit per type. Three
//! catalog entries have reviewed catalog-only dispositions and no body codec.
//! Packed and full GUIDs are distinct; seats preserve their signed raw octet.
//! Movement-bearing bodies reuse validated shared `MovementInfo`. This module
//! performs no vehicle eligibility, ownership, seat, or movement-policy checks.
//!
//! Complete decoders reject trailing bytes. Encoders reserve exact owned output
//! before writing; failures expose no partial message. Native EOF behavior is
//! not claimed.

pub use self::cancel_expected_ride_aura::SmsgOnCancelExpectedRideVehicleAura;
pub use self::change_seats::CmsgChangeSeatsOnControlledVehicle;
pub use self::dismiss_controlled::CmsgDismissControlledVehicle;
pub use self::eject_passenger::CmsgControllerEjectPassenger;
pub use self::error::VehicleError;
pub use self::player_data::SmsgPlayerVehicleData;
pub use self::player_enter::CmsgPlayerVehicleEnter;
pub use self::request_exit::CmsgRequestVehicleExit;
pub use self::request_next_seat::CmsgRequestVehicleNextSeat;
pub use self::request_prev_seat::CmsgRequestVehiclePrevSeat;
pub use self::seat::VehicleSeat;
pub use self::switch_seat::CmsgRequestVehicleSwitchSeat;

mod cancel_expected_ride_aura;
mod change_seats;
mod dismiss_controlled;
mod eject_passenger;
mod error;
mod player_data;
mod player_enter;
mod request_exit;
mod request_next_seat;
mod request_prev_seat;
mod seat;
mod switch_seat;
