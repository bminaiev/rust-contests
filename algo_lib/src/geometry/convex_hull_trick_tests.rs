#[cfg(test)]
mod tests {
    use crate::geometry::convex_hull_trick::{ConvexHullTrick, Line};
    use crate::misc::rand::Random;
    use std::cmp::Reverse;

    fn check(coeffs: &[(i64, i64)], xs: &[i64]) {
        let lines: Vec<_> = coeffs
            .iter()
            .enumerate()
            .map(|(id, &(a, b))| Line { a, b, id })
            .collect();
        let mut hull = ConvexHullTrick::new(lines.clone());
        let best = |x| {
            *lines
                .iter()
                .min_by_key(|l| (Reverse(l.eval(x)), l.a, l.id))
                .unwrap()
        };
        for _ in 0..2 {
            for (&x, &y) in xs.iter().zip(xs.iter().rev()) {
                assert_eq!(hull.get(y), best(y));
                assert_eq!(hull.get_iter(x), best(x));
            }
            hull.iter_reset();
        }
    }

    #[test]
    fn extremes() {
        let (lo, hi) = (i64::MIN, i64::MAX);
        let xs = [lo, lo + 1, -2, -1, 0, 0, 1, 2, hi - 1, hi];
        check(&[(lo, hi)], &xs);
        check(&[(0, hi), (1, lo)], &xs);
        check(&[(0, lo), (1, hi)], &xs);
        check(&[(hi, lo), (lo, hi), (0, lo), (lo, lo), (hi, lo)], &xs);
        check(&[(lo, lo), (hi, hi), (lo + 1, hi)], &xs);
        check(&[(lo, hi - 2), (hi - 1, hi - 1), (hi, hi)], &xs);
        check(&[(lo, hi), (lo + 1, hi - 1), (hi, hi - 2)], &xs);
    }

    #[test]
    fn ties() {
        let xs = [-2, -1, 0, 0, 1, 2];
        check(&[(2, 3), (-2, 3), (0, 3), (-2, 3)], &xs);
        check(&[(1, 4), (1, 5), (1, 5), (1, 2)], &xs);
        check(&[(-2, 0), (-1, 1), (0, 2), (1, 1), (2, 0)], &xs);
    }

    #[test]
    fn full_range() {
        let mut rnd = Random::new(787788);
        for n in 1..=100 {
            let lines: Vec<_> = (0..n)
                .map(|_| (rnd.gen_u64() as i64, rnd.gen_u64() as i64))
                .collect();
            let mut xs = vec![i64::MIN, -1, 0, 1, i64::MAX];
            xs.extend((0..20).map(|_| rnd.gen_u64() as i64));
            xs.sort();
            check(&lines, &xs);
        }
    }

    #[test]
    fn stress() {
        let mut rnd = Random::new(787788);
        for n in 1..=50 {
            for _ in 0..20 {
                let lines: Vec<_> = (0..n)
                    .map(|_| (rnd.gen_range(-5..6), rnd.gen_range(-20..21)))
                    .collect();
                let mut xs = rnd.gen_vec(30, -25..26);
                xs.sort();
                check(&lines, &xs);
            }
        }
    }
}
