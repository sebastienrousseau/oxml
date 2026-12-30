// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! Kani proofs for the budget and depth arithmetic in `limits.rs`.
//!
//! Compiled only under `cargo kani` (`cfg(kani)`), so they add nothing
//! to a normal, `no_std` or documentation build. Each harness covers
//! every value of its `usize` inputs, not a sample; see
//! `docs/TESTING.md` for how to run them.

use super::{Limits, charge, check_bytes, enter_entity};
use crate::ErrorKind;

/// The true sum, saturated at `usize::MAX`, computed without `usize`
/// arithmetic so it cannot share a bug with the code under proof.
fn saturated_sum(a: usize, b: usize) -> u128 {
    (a as u128 + b as u128).min(usize::MAX as u128)
}

/// `charge` never panics, never lowers the total, adds exactly the
/// amount (saturating, never wrapping), and refuses exactly when the
/// total passes `max`.
#[kani::proof]
fn charge_is_exact_monotone_and_refuses_past_max() {
    let start: usize = kani::any();
    let max: usize = kani::any();
    let amount: usize = kani::any();
    let mut spent = start;
    let ok = charge(&mut spent, max, amount);

    assert!(spent >= start, "a charge lowered the total");
    assert_eq!(spent as u128, saturated_sum(start, amount));
    assert_eq!(ok, spent <= max, "refused within, or allowed past, max");
    if max < usize::MAX {
        // A bounded budget: saturation never lets an overflowing charge
        // through, because the saturated total is above `max`.
        assert_eq!(ok, start as u128 + amount as u128 <= max as u128);
    }
    if ok && start.checked_add(amount).is_some() {
        assert_eq!(spent, start + amount, "a successful charge under-charged");
    }
}

/// Once a budget refuses, every later charge refuses too: a refused
/// total cannot be talked back under the limit.
#[kani::proof]
fn a_refused_budget_stays_refused() {
    let max: usize = kani::any();
    let mut spent: usize = kani::any();
    let first = charge(&mut spent, max, kani::any());
    kani::assume(!first);
    assert!(!charge(&mut spent, max, kani::any()));
}

/// From any depth within the limit, entering one more entity either
/// lands exactly one deeper and still within the limit, or is refused
/// and only at the limit itself.
#[kani::proof]
fn entering_an_entity_stays_within_the_limit() {
    let max: usize = kani::any();
    let depth: usize = kani::any();
    kani::assume(depth <= max);
    match enter_entity(depth, max) {
        Some(next) => {
            assert_eq!(next, depth + 1);
            assert!(next <= max);
        }
        None => assert_eq!(depth, max),
    }
}

/// Steps in [`an_entity_walk_stays_within_zero_and_max`].
const WALK_STEPS: usize = 8;

/// Any sequence of enters and leaves from depth 0, as the `ATTLIST`
/// default walk in `dtd.rs` makes them (a leave is a pop, so only
/// from a non-empty stack), keeps the depth within `0..=max`, and is
/// refused only at `max`.
#[kani::proof]
#[kani::unwind(9)]
fn an_entity_walk_stays_within_zero_and_max() {
    let max: usize = kani::any();
    let mut depth = 0usize;
    for _ in 0..WALK_STEPS {
        if kani::any() {
            match enter_entity(depth, max) {
                Some(next) => depth = next,
                None => assert_eq!(depth, max, "refused below the limit"),
            }
        } else if depth > 0 {
            depth -= 1;
        }
        assert!(depth <= max);
    }
}

/// `check_bytes` refuses exactly the lengths past a set limit, and
/// none when the limit is unset.
#[kani::proof]
fn check_bytes_refuses_exactly_past_the_limit() {
    let len: usize = kani::any();
    let limit: Option<usize> = kani::any();
    let refused = check_bytes(len, limit, ErrorKind::InputTooLarge, 0).is_err();
    assert_eq!(refused, limit.is_some_and(|max| len > max));
}

/// `check_nodes` refuses a reservation whose total overflows, whatever
/// the limit, and otherwise exactly the totals past `max_nodes`.
#[kani::proof]
fn check_nodes_refuses_overflow_and_totals_past_the_limit() {
    let mut limits = Limits::default();
    limits.max_nodes = kani::any();
    let current: usize = kani::any();
    let additional: usize = kani::any();
    let refused = limits.check_nodes(current, additional, 0).is_err();
    let total = current as u128 + additional as u128;
    let expected = total > usize::MAX as u128
        || limits.max_nodes.is_some_and(|max| total > max as u128);
    assert_eq!(refused, expected);
}
