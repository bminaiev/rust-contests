//! Point assignments and nonempty range queries with any associative join.
//!
//! ```
//! use algo_lib::seg_trees::simple_seg_tree::SimpleSegTree;
//!
//! let a = [7, 2, 3, 9, 1];
//! let mut st = SimpleSegTree::new(a.len(), |i| a[i], |&x, &y| x.max(y));
//! assert_eq!(st.get(1..3), 3);
//! assert_eq!(st.first_true(1..5, |&max| max >= 7), 3);
//! st.update_point(3, 0);
//! assert_eq!(st.first_true(1.., |&max| max >= 7), 5);
//! ```

use super::prefix_search::{bounds, search_blocks, Prefix};
use std::ops::RangeBounds;

/// Bottom-up tree with 2n slots, O(n) construction and O(log n) operations.
/// The join need not be commutative and no identity element is required.
pub struct SimpleSegTree<T, F> {
    nodes: Vec<T>,
    join: F,
}

impl<T: Clone, F: Fn(&T, &T) -> T> SimpleSegTree<T, F> {
    pub fn new(n: usize, init: impl FnMut(usize) -> T, join: F) -> Self {
        let mut nodes = Vec::with_capacity(2 * n);
        let mut leaves = (0..n).map(init);
        if let Some(first) = leaves.next() {
            nodes.resize(n + 1, first);
            nodes.extend(leaves);
            for i in (1..n).rev() {
                nodes[i] = join(&nodes[2 * i], &nodes[2 * i + 1]);
            }
        }
        Self { nodes, join }
    }

    pub fn len(&self) -> usize {
        self.nodes.len() / 2
    }

    pub fn update_point(&mut self, pos: usize, value: T) {
        assert!(pos < self.len());
        let mut i = self.len() + pos;
        self.nodes[i] = value;
        while i > 1 {
            i >>= 1;
            self.nodes[i] = (self.join)(&self.nodes[2 * i], &self.nodes[2 * i + 1]);
        }
    }

    /// Fold a nonempty range in left-to-right order.
    pub fn get(&self, range: impl RangeBounds<usize>) -> T {
        let range = bounds(range, self.len());
        assert!(!range.is_empty());
        let mut l = self.len() + range.start;
        let mut r = self.len() + range.end;
        if r == l + 1 {
            return self.nodes[l].clone();
        }
        // The highest differing bit separates the two boundary paths. Take
        // the largest aligned block at each end, then skip straight to the
        // next sibling by adding (or removing) the lowest set bit.
        let height = (l ^ (r - 1)).ilog2();
        let mid = (r - 1) >> height << height;
        let lh = l.trailing_zeros().min(height);
        let rh = r.trailing_zeros().min(height);
        let mut left = self.nodes[l >> lh].clone();
        let mut right = self.nodes[(r >> rh) - 1].clone();
        l += 1 << lh;
        r -= 1 << rh;
        while l < mid {
            left = (self.join)(&left, &self.nodes[l >> l.trailing_zeros()]);
            l += l & (!l + 1);
        }
        while r > mid {
            right = (self.join)(&self.nodes[(r >> r.trailing_zeros()) - 1], &right);
            r &= r - 1;
        }
        (self.join)(&left, &right)
    }

    /// For `l..r`, return the first zero-based position `i` in that range where
    /// `pred` holds for the aggregate of `l..=i`. Return `r` if there is no match.
    /// The predicate must stay true as the prefix grows. Empty prefixes are never tested.
    pub fn first_true(
        &self,
        range: impl RangeBounds<usize>,
        pred: impl FnMut(&T) -> bool,
    ) -> usize {
        let mut prefix = Prefix::new(pred);
        search_blocks(self.len(), bounds(range, self.len()), |v, _| {
            prefix.test(&self.nodes[v], &self.join)
        })
    }
}
