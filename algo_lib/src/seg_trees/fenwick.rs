//! ```
//! use algo_lib::seg_trees::fenwick::Fenwick;
//!
//! let mut fw = Fenwick::new(6);
//! fw.add(0, 10);
//! fw.add(2, 2);
//! fw.add(4, 1);
//! assert_eq!(fw.first_true(2.., |sum| sum >= 3), 4);
//! assert_eq!(fw.first_true(2..5, |sum| sum >= 4), 5);
//! ```

use super::prefix_search::bounds;
use std::ops::{Range, RangeBounds};

use crate::misc::num_traits::Number;

#[allow(dead_code)]
#[derive(Clone)]
pub struct Fenwick<T: Number> {
    values: Vec<T>,
}

impl<T: Number> Fenwick<T> {
    /// For `l..r`, return the first zero-based position `i` in that range where
    /// `pred` holds for the sum of `l..=i`. Return `r` if there is no match.
    /// The predicate must stay true as the prefix grows. Empty prefixes are never tested.
    /// Takes O(log n) by binary lifting over the stored partial sums.
    pub fn first_true(
        &self,
        range: impl RangeBounds<usize>,
        mut pred: impl FnMut(T) -> bool,
    ) -> usize {
        let range = bounds(range, self.len());
        let before = self.get_range_sum(0..range.start);
        let mut pos = 0;
        let mut sum = T::ZERO;
        let mut step = range.end.next_power_of_two();
        while step > 0 {
            let next = pos + step;
            if next <= range.end {
                let candidate = sum + self.values[next - 1];
                if next <= range.start || !pred(candidate - before) {
                    pos = next;
                    sum = candidate;
                }
            }
            step >>= 1;
        }
        pos
    }

    #[allow(dead_code)]
    pub fn get_sum(&self, mut pos: usize) -> T {
        let mut res = T::ZERO;
        loop {
            res += self.values[pos];
            pos = pos & (pos + 1);
            if pos == 0 {
                return res;
            }
            pos -= 1;
        }
    }

    pub fn get_range_sum(&self, range: Range<usize>) -> T {
        if range.end == 0 || range.start > range.end {
            return T::ZERO;
        }
        let res = self.get_sum(range.end - 1);
        if range.start == 0 {
            res
        } else {
            res - self.get_sum(range.start - 1)
        }
    }

    pub fn get_suffix_sum(&self, pos: usize) -> T {
        let total = self.get_sum(self.values.len() - 1);
        let before = if pos == 0 {
            T::ZERO
        } else {
            self.get_sum(pos - 1)
        };
        total - before
    }

    #[allow(dead_code)]
    pub fn add(&mut self, mut pos: usize, change: T) {
        while pos < self.values.len() {
            self.values[pos] += change;
            pos |= pos + 1;
        }
    }

    #[allow(dead_code)]
    pub fn new(n: usize) -> Self {
        let values = vec![T::ZERO; n];
        Fenwick { values }
    }

    pub fn new_pow2(n: usize) -> Self {
        Self::new(n.next_power_of_two())
    }

    pub fn clear(&mut self) {
        for x in self.values.iter_mut() {
            *x = T::ZERO;
        }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }
}
