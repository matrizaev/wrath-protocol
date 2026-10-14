//! Shared codec failures and caller-selected resource accounting.
//!
//! These utilities do not decode packets or impose native wire limits. A codec
//! must check wire feasibility and charge its allocation and work before the
//! corresponding operation. Nested codecs share the same [`Budget`].

pub use self::budget::{Budget, Limits};
pub use self::error::{CodecError, Resource};

mod budget;
mod error;
