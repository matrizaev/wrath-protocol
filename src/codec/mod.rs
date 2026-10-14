//! Shared checked byte primitives and errors used by protocol codecs.

pub use self::error::{ReadError, WriteError};

mod error;
pub(crate) mod reader;
pub(crate) mod writer;
