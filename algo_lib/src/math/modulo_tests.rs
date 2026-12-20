#[cfg(test)]
pub mod tests {
    use crate::math::modulo_31::Mod31;
    use crate::math::modulo_61::Mod61;
    use crate::math::{modulo::*, modulo_pair::ModPair998_007};
    use crate::misc::num_traits::Number;
    use crate::misc::rand::Random;

    type Mod = Mod7;

    fn check_mersenne<T: Number>(new: fn(i128) -> T, p: i128) {
        let check = |a: i128, b: i128| {
            let (x, y) = (new(a), new(b));
            let (a, b) = (a.rem_euclid(p), b.rem_euclid(p));
            assert_eq!(x.to_i128(), a);
            assert_eq!((x + y).to_i128(), (a + b) % p);
            assert_eq!((x - y).to_i128(), (a - b).rem_euclid(p));
            assert_eq!((x * y).to_i128(), a * b % p);
            if b != 0 {
                assert_eq!(x / y * y, x);
            }
        };
        let edges = [i128::MIN, -p, -1, 0, 1, p - 2, p - 1, p, p + 1, i128::MAX];
        for a in edges {
            for b in edges {
                check(a, b);
            }
        }
        let mut rnd = Random::new(787788);
        for _ in 0..1000 {
            check(rnd.gen_u64() as i128, rnd.gen_u64() as i128);
        }
    }

    #[test]
    fn mersenne() {
        check_mersenne(Mod31::new, (1 << 31) - 1);
        check_mersenne(Mod61::new, (1 << 61) - 1);
        assert_eq!(
            Mod31::new(u128::MAX).value() as u128,
            u128::MAX % Mod31::MOD as u128
        );
        assert_eq!(
            Mod61::new(u128::MAX).value() as u128,
            u128::MAX % Mod61::MOD as u128
        );
    }

    #[test]
    fn add() {
        let x = Mod::new(1);
        let y = Mod::new(2);
        assert_eq!(format!("{}", x + y), "3");
    }

    #[test]
    fn sub() {
        let x = Mod::new(1);
        let y = Mod::new(2);
        assert_eq!(format!("{}", x - y), "1000000006");
        assert_eq!(format!("{:?}", x - y), "-1");
    }

    #[test]
    fn mul() {
        let x = Mod::new(3);
        let y = Mod::new(5);
        assert_eq!(format!("{}", x * y), "15");
    }

    #[test]
    fn mul_large_residues() {
        fn check<M: ModuloTrait>() {
            let mut x = M::from_i32(-1);
            let y = M::from_i32(-2);
            assert_eq!(x * y, M::TWO);
            x *= y;
            assert_eq!(x, M::TWO);
        }
        check::<Mod7>();
        check::<Mod9>();
        check::<Mod_998_244_353>();
    }

    #[test]
    fn div() {
        let x = Mod::new(3);
        let y = Mod::new(5);
        assert_eq!(format!("{}", x / y), "200000002");
        assert_eq!(format!("{:?}", x / y), "3/5");
    }

    #[test]
    fn div_assign() {
        let mut x = Mod::new(3);
        let y = Mod::new(5);
        x /= y;
        assert_eq!(format!("{}", x), "200000002");
        assert_eq!(format!("{:?}", x), "3/5");
    }

    #[test]
    fn dbg_format() {
        let x = Mod::new(1) / Mod::new(2);
        let y = Mod::new(1) / Mod::new(3);
        assert_eq!(format!("{}", x + y), "833333340");
        assert_eq!(format!("{:?}", x + y), "5/6");
        assert_eq!(format!("{:?}", y - x), "-1/6");
    }

    #[test]
    fn dbg_format_big() {
        let x = Mod::new(123) / Mod::new(457);
        assert_eq!(format!("{:?}", x), "(?? 262582059 ??)");
    }

    #[test]
    fn dbg_format_more() {
        assert_eq!(format!("{:?}", Mod::new(1)), "1");
        assert_eq!(format!("{:?}", Mod::new(3)), "3");
        assert_eq!(format!("{:?}", Mod::new(-5)), "-5");
    }

    #[test]
    fn consts() {
        let one = Mod::ONE - Mod::ZERO;
        assert_eq!(format!("{:?}", one), "1");
    }

    #[test]
    fn pair() {
        type Mod = ModPair998_007;
        let x = Mod::new(1);
        let y = Mod::new(2);
        assert_eq!(format!("{:?}", x + y), "(3,3)");
    }

    #[test]
    fn pair_big() {
        type Mod = ModPair998_007;
        let x = Mod::new(1_000_000_000);
        let y = Mod::new(1_000_000_000);
        assert_eq!(format!("{:?}", x + y), "((?? 3511294 ??),-14)");
    }
}
