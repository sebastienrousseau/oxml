// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! Kani proofs for [`Budget::charge`] and [`Budget::string`], the
//! reservations every bounded `XPath` evaluation makes.
//!
//! Compiled only under `cargo kani`; see `docs/TESTING.md`.

use core::cell::Cell;

use super::Budget;
use crate::xpath::{EvalError, EvalLimits};

/// A bounded budget with `work` and `strings` units left.
fn bounded(work: usize, strings: usize) -> Budget {
    Budget {
        limits: Some(EvalLimits {
            max_work: work,
            max_nodes: 0,
            max_string_bytes: strings,
        }),
        work: Cell::new(work),
        strings: Cell::new(strings),
        document_cost: 0,
        name_bytes: 0,
    }
}

/// `Budget::charge` succeeds exactly when the units are still left,
/// then takes exactly that many; a refusal takes nothing. The
/// remainder never grows and never wraps.
#[kani::proof]
fn charge_takes_exactly_what_is_left_or_refuses() {
    let left: usize = kani::any();
    let units: usize = kani::any();
    let budget = bounded(left, kani::any());
    let result = budget.charge(units);

    assert!(budget.work.get() <= left, "a charge grew the remainder");
    if units <= left {
        assert!(result.is_ok());
        assert_eq!(budget.work.get(), left - units);
    } else {
        // The variant, not its `&str`: comparing the resource name
        // sends CBMC through an unbounded `memcmp`. Unit tests check
        // the name.
        assert!(matches!(result, Err(EvalError::LimitExceeded(_))));
        assert_eq!(budget.work.get(), left);
    }
}

/// `Budget::string` succeeds exactly when the bytes fit both the work
/// and the string remainders, and on success takes them from both.
#[kani::proof]
fn string_charges_work_and_string_bytes() {
    let work: usize = kani::any();
    let strings: usize = kani::any();
    let bytes: usize = kani::any();
    let budget = bounded(work, strings);
    let ok = budget.string(bytes).is_ok();

    assert_eq!(ok, bytes <= work && bytes <= strings);
    assert!(budget.work.get() <= work);
    assert!(budget.strings.get() <= strings);
    if ok {
        assert_eq!(budget.work.get(), work - bytes);
        assert_eq!(budget.strings.get(), strings - bytes);
    }
}

/// An unbounded budget (`XPath::evaluate`) accepts every charge and
/// never touches its counters.
#[kani::proof]
fn an_unbounded_budget_charges_nothing() {
    let budget = Budget {
        limits: None,
        work: Cell::new(usize::MAX),
        strings: Cell::new(usize::MAX),
        document_cost: 0,
        name_bytes: 0,
    };
    let units: usize = kani::any();
    assert!(budget.charge(units).is_ok());
    assert!(budget.string(units).is_ok());
    assert_eq!(budget.work.get(), usize::MAX);
    assert_eq!(budget.strings.get(), usize::MAX);
}
