//! Integration and property tests for `add_mod`, using only the public API.

use proptest::prelude::*;
use vectorlab_core::{ArithmeticError, add_mod};

proptest! {
    #[test]
    fn commutative(m in 1u64.., a in any::<u64>(), b in any::<u64>()) {
        let (a, b) = (a % m, b % m);
        prop_assert_eq!(add_mod(a, b, m), add_mod(b, a, m));
    }

    #[test]
    fn zero_is_identity(m in 1u64.., a in any::<u64>()) {
        let a = a % m;
        prop_assert_eq!(add_mod(a, 0, m), Ok(a));
    }

    #[test]
    fn result_is_reduced(m in 1u64.., a in any::<u64>(), b in any::<u64>()) {
        let (a, b) = (a % m, b % m);
        prop_assert!(add_mod(a, b, m).unwrap() < m);
    }
}

#[test]
fn error_is_displayable_and_a_std_error() {
    let e: Box<dyn std::error::Error> = Box::new(ArithmeticError::ZeroModulus);
    assert_eq!(e.to_string(), "modulus must be non-zero");
}
