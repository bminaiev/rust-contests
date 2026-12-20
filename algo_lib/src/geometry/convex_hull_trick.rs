//! ```
//! use algo_lib::geometry::convex_hull_trick::{ConvexHullTrick, Line};
//!
//! let mut hull = ConvexHullTrick::new(vec![
//!     Line { a: -1, b: 3, id: 0 },
//!     Line { a: 2, b: 0, id: 1 },
//! ]);
//! let best = hull.get(4); // Line maximizing a*x + b at x = 4.
//! assert_eq!((best.id, best.eval(4)), (1, 8));
//!
//! // get_iter takes non-decreasing x until iter_reset().
//! assert_eq!(hull.get_iter(0).id, 0);
//! assert_eq!(hull.get_iter(2).id, 1);
//! hull.iter_reset();
//! assert_eq!(hull.get_iter(0).id, 0);
//! ```

use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Line {
    pub a: i64,
    pub b: i64,
    pub id: usize,
}

impl Line {
    pub fn eval(&self, x: i64) -> i128 {
        self.a as i128 * x as i128 + self.b as i128
    }

    fn last_best_x(&self, next: &Self) -> i128 {
        (self.b as i128 - next.b as i128).div_euclid(next.a as i128 - self.a as i128)
    }

    fn below_chord(&self, left: &Self, right: &Self) -> bool {
        // Shift intercepts into u64. The weights sum to at most u64::MAX.
        let y = |l: &Line| l.b.abs_diff(i64::MIN) as u128;
        let dl = self.a.abs_diff(left.a) as u128;
        let dr = self.a.abs_diff(right.a) as u128;
        y(self) * (dl + dr) <= y(left) * dr + y(right) * dl
    }
}

#[derive(Clone, Default)]
pub struct ConvexHullTrick {
    hull: Vec<(i128, Line)>,
    pos: usize,
    current: (i128, Line),
}

impl ConvexHullTrick {
    // Only prefix maxima of b can win at x <= 0, and suffix maxima at x > 0.
    fn candidates(lines: &mut [Line]) -> [&[Line]; 2] {
        let mut left = 0;
        let mut peak = 0;
        for i in 1..lines.len() {
            if lines[i].b > lines[left].b {
                left += 1;
                lines[left] = lines[i];
                peak = i;
            }
        }
        let mut right = lines.len();
        for i in (peak + 1..lines.len()).rev() {
            if right == lines.len() || lines[i].b > lines[right].b {
                right -= 1;
                lines[right] = lines[i];
            }
        }
        [&lines[1..=left], &lines[right..]]
    }

    pub fn new(mut lines: Vec<Line>) -> Self {
        assert!(!lines.is_empty());
        lines.sort_unstable_by_key(|l| l.a);
        lines.dedup_by(|next, prev| {
            if next.a != prev.a {
                return false;
            }
            if (next.b, Reverse(next.id)) > (prev.b, Reverse(prev.id)) {
                *prev = *next;
            }
            true
        });

        let mut hull = vec![];
        let mut last = lines[0];
        for part in Self::candidates(&mut lines) {
            for &line in part {
                let right = part.last().unwrap();
                if line.a != right.a && line.below_chord(&last, right) {
                    continue;
                }
                let mut end = last.last_best_x(&line);
                while let Some(&(x, prev)) = hull.last() {
                    if x < end {
                        break;
                    }
                    hull.pop();
                    last = prev;
                    end = last.last_best_x(&line);
                }
                hull.push((end, last));
                last = line;
            }
        }
        hull.push((i128::MAX, last));
        Self {
            current: hull[0],
            hull,
            pos: 0,
        }
    }

    pub fn get(&self, x: i64) -> Line {
        let pos = self.hull.partition_point(|&(end, _)| end < x as i128);
        self.hull[pos].1
    }

    #[inline]
    pub fn get_iter(&mut self, x: i64) -> Line {
        assert!(!self.hull.is_empty());
        while self.current.0 < x as i128 {
            self.pos += 1;
            self.current = self.hull[self.pos];
        }
        self.current.1
    }

    pub fn iter_reset(&mut self) {
        self.pos = 0;
        self.current = self.hull.first().copied().unwrap_or_default();
    }
}
