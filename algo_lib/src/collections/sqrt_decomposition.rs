//! ```
//! use algo_lib::collections::sqrt_decomposition::{Part, SqrtDecomposition, SqrtNode};
//!
//! #[derive(Clone)]
//! struct Sum(i64);
//! impl SqrtNode for Sum {
//!     type Value = i64;
//!     fn relax(&mut self, _: &mut [i64]) {}
//!     fn rebuild(&mut self, values: &[i64]) { self.0 = values.iter().sum(); }
//! }
//!
//! let mut sqrt = SqrtDecomposition::new(vec![1, 2, 3, 4], 2, Sum(0));
//! sqrt.iter_mut(0..1, |part| {
//!     if let Part::Single(x) = part { *x += 10; }
//! });
//! let mut sum = 0;
//! sqrt.iter_mut(0..3, |part| match part {
//!     Part::Full(block) => sum += block.0,
//!     Part::Single(x) => sum += *x,
//! });
//! assert_eq!(sum, 16);
//!
//! let mut prefix = 0;
//! let stopped = sqrt.iter_mut_with_stop(0..4, |part| {
//!     prefix += match part { Part::Full(b) => b.0, Part::Single(x) => *x };
//!     prefix >= 10
//! });
//! assert!(stopped);
//! assert_eq!(prefix, 13); // Stopped after the first block.
//! ```

use std::collections::BTreeSet;
use std::ops::Range;

pub trait SqrtNode: Clone {
    type Value: Clone;

    /// Apply pending updates to the raw values before the first partial access.
    fn relax(&mut self, raw_values: &mut [Self::Value]);
    /// Build the block initially and after partial accesses, before its next full visit.
    fn rebuild(&mut self, raw_values: &[Self::Value]);
}

pub struct SqrtDecomposition<T: SqrtNode> {
    raw_values: Vec<T::Value>,
    block_size: usize,
    blocks: Vec<T>,
    dirty: BTreeSet<usize>,
}

pub enum Part<'a, T: SqrtNode> {
    Full(&'a mut T),
    Single(&'a mut T::Value),
}

impl<T: SqrtNode> SqrtDecomposition<T> {
    pub fn new(raw_values: Vec<T::Value>, block_size: usize, empty_block: T) -> Self {
        assert!(block_size > 0);
        let blocks = raw_values
            .chunks(block_size)
            .map(|values| {
                let mut block = empty_block.clone();
                block.rebuild(values);
                block
            })
            .collect();
        Self {
            raw_values,
            block_size,
            blocks,
            dirty: BTreeSet::new(),
        }
    }

    fn full_blocks(&self, range: &Range<usize>) -> Range<usize> {
        let end = if range.end == self.raw_values.len() {
            self.blocks.len()
        } else {
            range.end / self.block_size
        };
        range.start.div_ceil(self.block_size)..end
    }

    fn block_range(&self, id: usize) -> Range<usize> {
        let start = id * self.block_size;
        start..(start + self.block_size).min(self.raw_values.len())
    }

    fn partial(&mut self, range: Range<usize>, f: &mut impl FnMut(Part<T>) -> bool) -> bool {
        let id = range.start / self.block_size;
        if self.dirty.insert(id) {
            let all = self.block_range(id);
            self.blocks[id].relax(&mut self.raw_values[all]);
        }
        self.raw_values[range]
            .iter_mut()
            .any(|x| f(Part::Single(x)))
    }

    fn full(&mut self, mut ids: Range<usize>, f: &mut impl FnMut(Part<T>) -> bool) -> bool {
        if ids.is_empty() {
            return false;
        }
        let mut visit = |block: &mut T| f(Part::Full(block));
        if !self.dirty.is_empty() {
            let mut dirty = self.dirty.extract_if(ids.clone(), |_| true);
            while let Some(id) = dirty.next() {
                if self.blocks[ids.start..id].iter_mut().any(&mut visit) {
                    // The next dirty block was extracted but never visited.
                    drop(dirty);
                    self.dirty.insert(id);
                    return true;
                }
                let start = id * self.block_size;
                let end = (start + self.block_size).min(self.raw_values.len());
                self.blocks[id].rebuild(&self.raw_values[start..end]);
                ids.start = id;
            }
        }
        self.blocks[ids].iter_mut().any(visit)
    }

    pub fn iter_mut<F: FnMut(Part<T>)>(&mut self, range: Range<usize>, mut f: F) {
        self.iter_mut_with_stop(range, |part| {
            f(part);
            false
        });
    }

    /// Visit parts from left to right. Stop and return `true` as soon as `f` returns `true`.
    pub fn iter_mut_with_stop<F: FnMut(Part<T>) -> bool>(
        &mut self,
        range: Range<usize>,
        mut f: F,
    ) -> bool {
        if range.is_empty() {
            return false;
        }
        let full = self.full_blocks(&range);
        let left_end = (full.start * self.block_size).min(range.end);
        let right_start = (full.end * self.block_size).max(left_end);
        if range.start < left_end && self.partial(range.start..left_end, &mut f) {
            return true;
        }
        if self.full(full, &mut f) {
            return true;
        }
        right_start < range.end && self.partial(right_start..range.end, &mut f)
    }
}
