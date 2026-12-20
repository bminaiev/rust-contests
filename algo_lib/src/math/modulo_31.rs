use crate::io::input::{Input, Readable};
use crate::io::output::{Output, Writable};
use crate::math::modulo_mersenne::impl_mersenne;
use crate::misc::num_traits::{ConvSimple, HasConstants, Number};

/// Integers modulo 2^31 - 1.
#[derive(Copy, Clone, Eq, PartialEq, Default, Ord, PartialOrd, Hash)]
pub struct Mod31(u32);

impl_mersenne!(Mod31, u32, 31);

impl std::ops::Mul for Mod31 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let x = self.0 as u64 * rhs.0 as u64;
        Self::reduce((x as u32 & Self::MOD) + (x >> 31) as u32)
    }
}
