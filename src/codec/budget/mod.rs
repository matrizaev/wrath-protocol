use super::{CodecError, Resource};

/// Explicit caller limits for one top-level codec operation and all its children.
///
/// There is no implicit default or application-specific cap. Zero permits work
/// that needs none of that resource. Use explicit maxima when unrestricted
/// accounting is intended; allocation and wire validity can still fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Limits {
    allocation_bytes: usize,
    work_units: usize,
    nesting_depth: usize,
}

impl Limits {
    /// Sets logical allocation bytes, codec-defined work units, and nesting depth.
    ///
    /// Allocation accounting includes requested temporary and retained storage,
    /// not allocator overhead or process RSS. The top-level codec has depth zero.
    pub const fn new(allocation_bytes: usize, work_units: usize, nesting_depth: usize) -> Self {
        Self {
            allocation_bytes,
            work_units,
            nesting_depth,
        }
    }

    /// Returns the maximum cumulative logical allocation charge.
    #[must_use]
    pub const fn allocation_bytes(self) -> usize {
        self.allocation_bytes
    }

    /// Returns the maximum cumulative work charge.
    #[must_use]
    pub const fn work_units(self) -> usize {
        self.work_units
    }

    /// Returns the maximum concurrent nesting depth below the top-level codec.
    #[must_use]
    pub const fn nesting_depth(self) -> usize {
        self.nesting_depth
    }
}

/// Monotonic allocation/work accounting shared by a codec and its children.
///
/// Charge before allocating or doing work. Charges are cumulative: dropping a
/// temporary buffer does not refund credit. This conservative accounting is not
/// a measurement of peak heap usage, a wall-clock timeout, or an allocator.
/// Codecs document their cost model and charge every relevant path.
///
/// A failed charge leaves every balance unchanged. A successful charge is not
/// rolled back if a later parse/allocation fails. Discard the budget at the end
/// of the top-level operation; never reset it for a nested field or list item.
///
/// ```
/// use wrath_protocol::codec::{Budget, Limits};
///
/// let mut budget = Budget::new(Limits::new(64, 100, 2));
/// budget.charge_elements(4, 8, 3)?;
/// assert_eq!(budget.remaining_allocation_bytes(), 32);
/// assert_eq!(budget.remaining_work_units(), 88);
/// # Ok::<(), wrath_protocol::codec::CodecError>(())
/// ```
#[derive(Debug)]
#[must_use]
pub struct Budget {
    limits: Limits,
    allocation_bytes: usize,
    work_units: usize,
    depth: usize,
}

impl Budget {
    /// Starts a top-level operation with explicit caller limits.
    pub const fn new(limits: Limits) -> Self {
        Self {
            allocation_bytes: limits.allocation_bytes,
            work_units: limits.work_units,
            depth: 0,
            limits,
        }
    }

    /// Returns the original caller limits, not the current balances.
    pub const fn limits(&self) -> Limits {
        self.limits
    }

    /// Returns unspent cumulative logical allocation credit.
    #[must_use]
    pub const fn remaining_allocation_bytes(&self) -> usize {
        self.allocation_bytes
    }

    /// Returns unspent cumulative work credit.
    #[must_use]
    pub const fn remaining_work_units(&self) -> usize {
        self.work_units
    }

    /// Returns current nesting depth; the top-level operation has depth zero.
    #[must_use]
    pub const fn nesting_depth(&self) -> usize {
        self.depth
    }

    /// Atomically charges logical allocation and work before an operation.
    ///
    /// # Errors
    ///
    /// Returns [`CodecError::BudgetExceeded`] if either balance is insufficient.
    /// Both balances remain unchanged on failure, including when allocation fits
    /// but work does not. Successful charges remain spent on later failures.
    pub fn charge(&mut self, allocation_bytes: usize, work_units: usize) -> Result<(), CodecError> {
        let allocation_remaining = self.allocation_bytes.checked_sub(allocation_bytes).ok_or(
            CodecError::BudgetExceeded {
                resource: Resource::AllocationBytes,
                requested: allocation_bytes,
                remaining: self.allocation_bytes,
            },
        )?;
        let work_remaining =
            self.work_units
                .checked_sub(work_units)
                .ok_or(CodecError::BudgetExceeded {
                    resource: Resource::WorkUnits,
                    requested: work_units,
                    remaining: self.work_units,
                })?;
        self.allocation_bytes = allocation_remaining;
        self.work_units = work_remaining;
        Ok(())
    }

    /// Checks element-size arithmetic and atomically charges a counted operation.
    ///
    /// The codec must separately prove the count feasible against remaining wire
    /// bytes before allocation or iteration. This method does not inspect input.
    ///
    /// # Errors
    ///
    /// Returns [`CodecError::LengthOverflow`] on either multiplication overflow,
    /// or [`CodecError::BudgetExceeded`] on insufficient credit. All balances
    /// remain unchanged on failure.
    pub fn charge_elements(
        &mut self,
        count: usize,
        allocation_bytes_per_element: usize,
        work_units_per_element: usize,
    ) -> Result<(), CodecError> {
        let allocation_bytes =
            count
                .checked_mul(allocation_bytes_per_element)
                .ok_or(CodecError::LengthOverflow {
                    context: "element allocation size",
                })?;
        let work_units =
            count
                .checked_mul(work_units_per_element)
                .ok_or(CodecError::LengthOverflow {
                    context: "element work cost",
                })?;
        self.charge(allocation_bytes, work_units)
    }

    /// Runs a child codec at one greater nesting depth with shared credit.
    ///
    /// Restores depth on every normal [`Result`] return, including child failure;
    /// successful allocation/work charges stay spent. Child errors are preserved
    /// through `E`, which must accept [`CodecError`] for entry failures. If caller
    /// code panics, discard this budget; unwinding restoration is not promised.
    ///
    /// # Errors
    ///
    /// Returns [`CodecError::BudgetExceeded`] converted to `E` without invoking
    /// the child if depth is exhausted. Checked depth overflow returns
    /// [`CodecError::LengthOverflow`]. Otherwise returns the child's error.
    pub fn with_nested<T, E>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<T, E>,
    ) -> Result<T, E>
    where
        E: From<CodecError>,
    {
        let remaining = self.limits.nesting_depth.checked_sub(self.depth).ok_or(
            CodecError::LengthOverflow {
                context: "remaining nesting depth",
            },
        )?;
        if remaining == 0 {
            return Err(CodecError::BudgetExceeded {
                resource: Resource::NestingDepth,
                requested: 1,
                remaining,
            }
            .into());
        }
        let previous_depth = self.depth;
        self.depth = previous_depth
            .checked_add(1)
            .ok_or(CodecError::LengthOverflow {
                context: "nesting depth",
            })?;
        let result = operation(self);
        self.depth = previous_depth;
        result
    }
}
