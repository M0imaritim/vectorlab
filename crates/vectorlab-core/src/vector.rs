use std::ops::{Add, Sub};

/// A fixed-size vector of `f64` components.
///
/// This type is intended for foundational numerical experiments. It is not
/// suitable for exact integer or finite-field cryptographic arithmetic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector<const N: usize> {
    pub components: [f64; N],
}

impl<const N: usize> Vector<N> {
    pub const fn new(components: [f64; N]) -> Self {
        Self { components }
    }

    pub fn dot(&self, other: &Self) -> f64 {
        self.components
            .iter()
            .zip(other.components.iter())
            .map(|(a, b)| a * b)
            .sum()
    }

    pub fn norm(&self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn scale(&self, scalar: f64) -> Self {
        Self::new(self.components.map(|component| component * scalar))
    }

    pub fn distance(&self, other: &Self) -> f64 {
        (*self - *other).norm()
    }
}

impl<const N: usize> Add for Vector<N> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(std::array::from_fn(|i| self.components[i] + rhs.components[i]))
    }
}

impl<const N: usize> Sub for Vector<N> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(std::array::from_fn(|i| self.components[i] - rhs.components[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::Vector;

    #[test]
    fn dot_product_and_norm() {
        let u = Vector::new([3.0, 4.0]);
        let v = Vector::new([1.0, 2.0]);

        assert_eq!(u.dot(&v), 11.0);
        assert_eq!(u.norm(), 5.0);
    }

    #[test]
    fn addition_and_subtraction() {
        let u = Vector::new([3.0, 4.0]);
        let v = Vector::new([1.0, 2.0]);

        assert_eq!(u + v, Vector::new([4.0, 6.0]));
        assert_eq!(u - v, Vector::new([2.0, 2.0]));
    }

    #[test]
    fn orthogonal_vectors_have_zero_dot_product() {
        let a = Vector::new([2.0, 3.0]);
        let b = Vector::new([3.0, -2.0]);

        assert_eq!(a.dot(&b), 0.0);
    }
}

