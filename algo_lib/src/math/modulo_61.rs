use crate::io::input::{Input, Readable};
use crate::io::output::{Output, Writable};
use crate::math::modulo_mersenne::impl_mersenne;
use crate::misc::num_traits::{ConvSimple, HasConstants, Number};

/// Integers modulo 2^61 - 1.
#[derive(Copy, Clone, Eq, PartialEq, Default, Ord, PartialOrd, Hash)]
pub struct Mod61(u64);

impl_mersenne!(Mod61, u64, 61);

impl std::ops::Mul for Mod61 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let x = self.0 as u128 * rhs.0 as u128;
        Self::reduce((x as u64 & Self::MOD) + (x >> 61) as u64)
    }
}
