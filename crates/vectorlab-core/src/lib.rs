//! Core mathematical primitives for VectorLab.
//!
//! **Educational code. Not for production cryptography.**
//!
//! Implementations here are for learning and experimentation, and are not
//! constant-time or audited.

use std::fmt;

///Errors returned by arithmetic routines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArithmeticError {
    ///The modulus was zero.
    ZeroModulus,
    ///An operand was not reduced  modulo modulus.
    OperandOutofRange {
        ///The offending operand.
        value: u64,
        ///The modulus it should have been less than.
        modulus: u64,
    },
}

impl fmt::Display for ArithmeticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroModulus => write!(f, "modulus must be non-zero"),
            Self::OperandOutofRange { value, modulus } => {
                write!(f, "operand {value} is not reduced modulo {modulus}")
            }
        }
    }
}

impl std::error::Error for ArithmeticError {}

/// Computes `(a + b) mod m` for operands already reduced modulo `m`.
///
/// # Errors
///
/// Returns [`ArithmeticError::ZeroModulus`] if `m == 0`, and
/// [`ArithmeticError::OperandOutofRange`] if `a >= m` or `b >= m`.
///
/// # Examples
///
/// ```
/// use vectorlab_core::add_mod;
///
/// assert_eq!(add_mod(5, 4, 7), Ok(2));
/// assert!(add_mod(1, 1, 0).is_err());
/// ```
pub fn add_mod(a: u64, b: u64, m: u64) -> Result<u64, ArithmeticError> {
    if m == 0 {
        return Err(ArithmeticError::ZeroModulus);
    }
    for value in [a, b] {
        if value >= m {
            return Err(ArithmeticError::OperandOutofRange { value, modulus: m });
        }
    }
    //widen to u128 so a + b cannot overflow for any u64 modulus.
    Ok(((u128::from(a) + u128::from(b)) % u128::from(m)) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_cases() {
        assert_eq!(add_mod(3, 2, 7), Ok(5));
        assert_eq!(add_mod(5, 4, 7), Ok(2));
        assert_eq!(add_mod(0, 0, 7), Ok(0));
    }

    #[test]
    fn boundary_cases() {
        assert_eq!(add_mod(0, 0, 1), Ok(0));
        assert_eq!(add_mod(6, 1, 7), Ok(0)); // wraps exactly to zero
        let m = u64::MAX;
        assert_eq!(add_mod(m - 1, m - 1, m), Ok(m - 2)); // would overflow in u64
    }

    #[test]
    fn invalid_inputs() {
        assert_eq!(add_mod(1, 1, 0), Err(ArithmeticError::ZeroModulus));
        assert_eq!(
            add_mod(7, 1, 7),
            Err(ArithmeticError::OperandOutofRange {
                value: 7,
                modulus: 7
            })
        );
    }
}
