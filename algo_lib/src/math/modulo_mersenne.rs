macro_rules! impl_mersenne {
    ($name:ident, $word:ty, $bits:literal) => {
        impl $name {
            pub const MOD: $word = (1 << $bits) - 1;
            pub const ZERO: Self = Self(0);
            pub const ONE: Self = Self(1);
            pub const TWO: Self = Self(2);

            pub fn new<T: Number>(x: T) -> Self {
                let v = x.to_i128();
                if v < 0 && x >= T::ZERO {
                    // A u128 above i128::MAX.
                    return Self((v as u128 % Self::MOD as u128) as $word);
                }
                Self(v.rem_euclid(Self::MOD as i128) as $word)
            }

            pub fn value(self) -> $word {
                self.0
            }

            pub fn i64(self) -> i64 {
                self.0 as i64
            }

            // For x < 2 * MOD, including a product after folding its upper bits.
            #[inline]
            fn reduce(x: $word) -> Self {
                Self(if x >= Self::MOD { x - Self::MOD } else { x })
            }

            fn pow(mut self, mut n: u64) -> Self {
                let mut res = Self::ONE;
                while n > 0 {
                    if n & 1 == 1 {
                        res *= self;
                    }
                    self *= self;
                    n >>= 1;
                }
                res
            }

            pub fn pown(self, n: usize) -> Self {
                self.pow(n as u64)
            }

            pub fn inv(self) -> Self {
                assert_ne!(self, Self::ZERO);
                self.pow(Self::MOD as u64 - 2)
            }

            pub fn gen_powers(base: Self, n: usize) -> Vec<Self> {
                std::iter::successors(Some(Self::ONE), |&x| Some(x * base))
                    .take(n)
                    .collect()
            }
        }

        impl std::ops::Add for $name {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self {
                Self::reduce(self.0 + rhs.0)
            }
        }

        impl std::ops::Sub for $name {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self {
                Self::reduce(self.0 + Self::MOD - rhs.0)
            }
        }

        impl std::ops::Div for $name {
            type Output = Self;

            #[allow(clippy::suspicious_arithmetic_impl)]
            fn div(self, rhs: Self) -> Self {
                self * rhs.inv()
            }
        }

        impl std::ops::AddAssign for $name {
            #[inline]
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl std::ops::SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl std::ops::MulAssign for $name {
            #[inline]
            fn mul_assign(&mut self, rhs: Self) {
                *self = *self * rhs;
            }
        }

        impl std::ops::DivAssign for $name {
            fn div_assign(&mut self, rhs: Self) {
                *self = *self / rhs;
            }
        }

        impl HasConstants<Self> for $name {
            const MAX: Self = Self(Self::MOD - 1);
            const MIN: Self = Self::ZERO;
            const ZERO: Self = Self::ZERO;
            const ONE: Self = Self::ONE;
            const TWO: Self = Self::TWO;
        }

        impl ConvSimple<Self> for $name {
            #[inline]
            fn from_i32(val: i32) -> Self {
                Self::new(val)
            }

            fn to_i32(self) -> i32 {
                self.0 as i32
            }

            fn to_f64(self) -> f64 {
                self.0 as f64
            }

            fn to_i128(self) -> i128 {
                self.0 as i128
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Debug::fmt(&self.0, f)
            }
        }

        impl Readable for $name {
            fn read(input: &mut Input) -> Self {
                Self::new(input.read::<i128>())
            }
        }

        impl Writable for $name {
            fn write(&self, output: &mut Output) {
                self.0.write(output);
            }
        }
    };
}

pub(crate) use impl_mersenne;
