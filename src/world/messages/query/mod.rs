//! Build-12340 query and template-response bodies.
//!
//! Currently includes UI-time request/reply only. Other query bodies remain
//! unimplemented pending their per-message evidence review. Complete body
//! decoders reject trailing bytes; native reader EOF behavior is not established.
//! Neither operation changes framing, header crypto, or caller-owned state.

pub use self::error::QueryError;
pub use self::ui_time_request::CmsgWorldStateUiTimerUpdate;
pub use self::ui_time_response::SmsgWorldStateUiTimerUpdate;

mod error;
mod ui_time_request;
mod ui_time_response;
