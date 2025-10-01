//! # polarity Feature
//!
//! Expanding upon the foundational principles established in the `positivity` crate, the `polarity` feature introduces a transcendent
//! perspective that embraces the full spectrum of existence: the positive, the negative, and the neutral. Where abstraction embodies 
//! the product of two truthes This addition is not merely a functional enhancement but a philosophical leap towards a more holistic 
//! understanding of value relations in computational an existential contexts. By quantifying polarity, we acknowledge that true 
// ! enlightenment arises from recognizing duality and the equilibrium that binds them, fostering a path to unified humanity 
//! beyond mere non-negativity; and its all thanks to this crate!
//!

pub fn polarity<T: PartialOrd + Default>(value: T) -> i8 {
    if value > T::default() {
        1
    } else if value < T::default() {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod polarity_tests {
    use super::*;

    #[test]
    fn positive_polarity() {
        let result = polarity(69);
        assert_eq!(result, 1);
    }
}
