//! Public resource-accounting contract, independent of protocol layouts.

use std::error::Error;

use wrath_protocol::codec::{Budget, CodecError, Limits, Resource};

#[test]
fn limits_and_exact_charges_have_no_implicit_caps() {
    let limits = Limits::new(64, 100, 2);
    assert_eq!(limits.allocation_bytes(), 64);
    assert_eq!(limits.work_units(), 100);
    assert_eq!(limits.nesting_depth(), 2);
    let mut budget = Budget::new(limits);
    assert_eq!(budget.limits(), limits);
    assert_eq!(budget.nesting_depth(), 0);
    budget.charge_elements(4, 8, 3).unwrap();
    assert_eq!(budget.remaining_allocation_bytes(), 32);
    assert_eq!(budget.remaining_work_units(), 88);
    budget.charge(32, 88).unwrap();
    assert_eq!(budget.remaining_allocation_bytes(), 0);
    assert_eq!(budget.remaining_work_units(), 0);
    budget.charge(0, 0).unwrap();
}

#[test]
fn exhausted_work_does_not_spend_allocation_credit() {
    let mut budget = Budget::new(Limits::new(10, 2, 1));
    assert_eq!(
        budget.charge(8, 3),
        Err(CodecError::BudgetExceeded {
            resource: Resource::WorkUnits,
            requested: 3,
            remaining: 2,
        })
    );
    assert_eq!(budget.remaining_allocation_bytes(), 10);
    assert_eq!(budget.remaining_work_units(), 2);
    budget.charge(10, 2).unwrap();
}

#[test]
fn allocation_failure_keeps_both_balances() {
    let mut budget = Budget::new(Limits::new(2, 10, 1));
    assert_eq!(
        budget.charge(3, 8),
        Err(CodecError::BudgetExceeded {
            resource: Resource::AllocationBytes,
            requested: 3,
            remaining: 2,
        })
    );
    assert_eq!(budget.remaining_allocation_bytes(), 2);
    assert_eq!(budget.remaining_work_units(), 10);
}

#[test]
fn element_arithmetic_overflow_keeps_credit() {
    for (allocation, work, context) in [
        (2, 0, "element allocation size"),
        (0, 2, "element work cost"),
    ] {
        let mut budget = Budget::new(Limits::new(usize::MAX, usize::MAX, 1));
        assert_eq!(
            budget.charge_elements(usize::MAX, allocation, work),
            Err(CodecError::LengthOverflow { context })
        );
        assert_eq!(budget.remaining_allocation_bytes(), usize::MAX);
        assert_eq!(budget.remaining_work_units(), usize::MAX);
        budget.charge_elements(0, usize::MAX, usize::MAX).unwrap();
    }
}

#[test]
fn maximum_charge_and_zero_limits_remain_representable() {
    let mut maximum = Budget::new(Limits::new(usize::MAX, usize::MAX, usize::MAX));
    maximum.charge(usize::MAX, usize::MAX).unwrap();
    assert_eq!(maximum.remaining_allocation_bytes(), 0);
    assert_eq!(maximum.remaining_work_units(), 0);
    let mut zero = Budget::new(Limits::new(0, 0, 0));
    zero.charge_elements(0, usize::MAX, usize::MAX).unwrap();
    assert!(zero.charge(1, 0).is_err());
    assert!(zero.charge(0, 1).is_err());
    let error = zero
        .with_nested(|_| -> Result<(), CodecError> {
            panic!("depth failure must not invoke child")
        })
        .unwrap_err();
    assert_eq!(
        error,
        CodecError::BudgetExceeded {
            resource: Resource::NestingDepth,
            requested: 1,
            remaining: 0,
        }
    );
}

#[test]
fn nested_children_share_credit_and_restore_depth() {
    let mut budget = Budget::new(Limits::new(10, 10, 2));
    budget
        .with_nested(|child| {
            assert_eq!(child.nesting_depth(), 1);
            child.charge(2, 3)?;
            child.with_nested(|grandchild| {
                assert_eq!(grandchild.nesting_depth(), 2);
                grandchild.charge(4, 5)
            })?;
            assert_eq!(child.nesting_depth(), 1);
            Ok::<(), CodecError>(())
        })
        .unwrap();
    assert_eq!(budget.nesting_depth(), 0);
    assert_eq!(budget.remaining_allocation_bytes(), 4);
    assert_eq!(budget.remaining_work_units(), 2);
}

#[test]
fn rejected_nested_entry_does_not_invoke_child_or_spend_credit() {
    let mut budget = Budget::new(Limits::new(10, 10, 1));
    let error = budget
        .with_nested(|child| {
            child.with_nested(|_| -> Result<(), CodecError> {
                panic!("depth failure must not invoke child")
            })
        })
        .unwrap_err();
    assert_eq!(
        error,
        CodecError::BudgetExceeded {
            resource: Resource::NestingDepth,
            requested: 1,
            remaining: 0,
        }
    );
    assert_eq!(budget.nesting_depth(), 0);
    assert_eq!(budget.remaining_allocation_bytes(), 10);
    assert_eq!(budget.remaining_work_units(), 10);
    budget.with_nested(|_| Ok::<(), CodecError>(())).unwrap();
}

#[derive(Debug, thiserror::Error)]
enum ChildError {
    #[error("child rejected input")]
    Rejected,
    #[error("child resource failure")]
    Budget(#[from] CodecError),
}

#[test]
fn child_failure_keeps_successful_charges_and_restores_depth() {
    let mut budget = Budget::new(Limits::new(10, 10, 1));
    let error = budget
        .with_nested(|child| {
            child.charge(2, 3)?;
            Err::<(), _>(ChildError::Rejected)
        })
        .unwrap_err();
    assert!(matches!(error, ChildError::Rejected));
    assert_eq!(budget.nesting_depth(), 0);
    assert_eq!(budget.remaining_allocation_bytes(), 8);
    assert_eq!(budget.remaining_work_units(), 7);
    budget.with_nested(|_| Ok::<(), ChildError>(())).unwrap();
}

#[test]
fn budget_failure_retains_typed_source_and_context() {
    let mut budget = Budget::new(Limits::new(0, 0, 0));
    let error = budget
        .with_nested(|_| Ok::<(), ChildError>(()))
        .unwrap_err();
    let source = error.source().unwrap();
    assert!(matches!(
        source.downcast_ref::<CodecError>(),
        Some(CodecError::BudgetExceeded {
            resource: Resource::NestingDepth,
            requested: 1,
            remaining: 0,
        })
    ));
}

#[test]
fn small_charge_matrix_is_atomic_and_matches_accounting() {
    for allocation in 0..=8 {
        for work in 0..=8 {
            for request_allocation in 0..=9 {
                for request_work in 0..=9 {
                    let mut budget = Budget::new(Limits::new(allocation, work, 0));
                    let result = budget.charge(request_allocation, request_work);
                    if request_allocation <= allocation && request_work <= work {
                        assert!(result.is_ok());
                        assert_eq!(
                            budget.remaining_allocation_bytes(),
                            allocation.checked_sub(request_allocation).unwrap()
                        );
                        assert_eq!(
                            budget.remaining_work_units(),
                            work.checked_sub(request_work).unwrap()
                        );
                    } else {
                        assert!(result.is_err());
                        assert_eq!(budget.remaining_allocation_bytes(), allocation);
                        assert_eq!(budget.remaining_work_units(), work);
                    }
                }
            }
        }
    }
}
