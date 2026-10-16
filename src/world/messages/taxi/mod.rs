//! Build-12340 taxi and mount bodies; framing, crypto and eligibility are separate.
//!
//! Complete decoding rejects trailing bytes, without mutating caller input.
//! Encoders build fresh owned output and expose no partial bytes on failure.
//! Masks, catalog words, status octets and node IDs retain raw bits, without
//! route databases, fare computation, mount permissions or session state.
//!
//! ```
//! use wrath_protocol::types::Guid;
//! use wrath_protocol::world::messages::taxi::{TaxiActivation, TaxiError};
//! let request = TaxiActivation::new(Guid::new(7), 1, 257);
//! assert_eq!(request.encoded_body_len()?, 16);
//! assert_eq!(TaxiActivation::decode_body(&request.encode_body()?)?, request);
//! # Ok::<(), TaxiError>(())
//! ```

pub use self::error::TaxiError;
pub use self::mount::{
    CmsgCancelMountAura, CmsgMountspecialAnim, SmsgDismount, SmsgMountspecialAnim, SmsgNewTaxiPath,
};
pub use self::nodes::{SmsgShowtaxinodes, SmsgTaxinodeStatus, TaxiMenu, TaxiNodeMask};
pub use self::path::{CmsgActivatetaxiexpress, TaxiActivation, TaxiPath};
pub use self::queries::{
    CmsgEnabletaxi, CmsgSetTaxiBenchmarkMode, CmsgTaxinodeStatusQuery, CmsgTaxiqueryavailablenodes,
};
pub use self::results::{
    ActivateTaxiReply, DismountResult, MountResult, SmsgActivatetaxireply, SmsgDismountresult,
    SmsgMountresult,
};

mod error;
mod mount;
mod nodes;
mod path;
mod queries;
mod results;
