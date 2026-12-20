use crate::math::modulo::Mod9;
use crate::math::modulo_61::Mod61;
use crate::misc::num_traits::Number;
use crate::strings::hash_string_context::{default_hash_context, HashContext};

fn check<T: Number>(make: fn(usize) -> HashContext<T>, modulus: u128) {
    let s: Vec<_> = (0..=255u8).collect();
    let ctx = make(s.len());
    let base = ctx.powers[1].to_i128() as u128;
    assert!((256..modulus - 1).contains(&base));
    if modulus.is_power_of_two() {
        assert_eq!(base % 2, 1);
    }
    let hash = ctx.make_string(&s);
    let pattern = ctx.make_string(&s[10..30]);
    assert_eq!(hash.calc_hash(10..30), pattern.calc_hash(0..20));
    for l in 0..=s.len() {
        let mut expected = 0;
        assert_eq!(hash.calc_hash(l..l), T::ZERO);
        for r in l..s.len() {
            expected = (expected * base + s[r] as u128) % modulus;
            assert_eq!(hash.calc_hash(l..r + 1).to_i128() as u128, expected);
        }
    }
}

#[test]
fn hash_moduli() {
    check::<Mod61>(default_hash_context, (1 << 61) - 1);
    check(HashContext::mod9, 1_000_000_009);
    check(HashContext::mod31, (1 << 31) - 1);
    check(HashContext::mod61, (1 << 61) - 1);
    check(HashContext::wrapping32, 1 << 32);
    check(HashContext::wrapping64, 1 << 64);
}

#[test]
fn explicit_multiplier() {
    let ctx = HashContext::new(3, Mod9::new(10));
    let s = ctx.make_string(&[1, 2, 3]);
    assert_eq!(s.calc_hash(0..3), Mod9::new(123));
}
