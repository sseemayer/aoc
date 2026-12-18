use std::hash::Hash;

/// A wrapper for a key to a symmetric matrix
///
/// Internally enforces that the first element is less than or equal to the second element, so that
/// (a, b) and (b, a) are treated as the same key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Symmetric<T: Ord + Clone + Copy + Hash>(T, T);

impl<T: Ord + Clone + Copy + Hash> Symmetric<T> {
    pub fn new(a: T, b: T) -> Self {
        if a <= b {
            Symmetric(a, b)
        } else {
            Symmetric(b, a)
        }
    }

    pub fn tuple(&self) -> (T, T) {
        (self.0, self.1)
    }
}

impl<T: Ord + Clone + Copy + Hash> Hash for Symmetric<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
        self.1.hash(state);
    }
}
