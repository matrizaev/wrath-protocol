//! Shared build-12340 movement wire structures; no gameplay or route policy.

/// Shared movement information, without outer mover GUID or opcode.
pub mod info;
/// Monster spline wire records and checked midpoint-offset packing.
pub mod spline;
