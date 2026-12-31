use std::ops::{Bound, Range, RangeBounds};

pub(super) fn bounds(range: impl RangeBounds<usize>, len: usize) -> Range<usize> {
    let l = match range.start_bound() {
        Bound::Unbounded => 0,
        Bound::Included(&i) => i,
        Bound::Excluded(&i) => i.checked_add(1).unwrap(),
    };
    let r = match range.end_bound() {
        Bound::Unbounded => len,
        Bound::Excluded(&i) => i,
        Bound::Included(&i) => i.checked_add(1).unwrap(),
    };
    assert!(l <= r && r <= len);
    l..r
}

// A rejected block becomes part of the prefix. A matching block is searched
// again in smaller pieces, so its contribution must not be committed yet.
pub(super) struct Prefix<T, F> {
    value: Option<T>,
    predicate: F,
}

impl<T: Clone, F: FnMut(&T) -> bool> Prefix<T, F> {
    pub(super) fn new(predicate: F) -> Self {
        Self {
            value: None,
            predicate,
        }
    }

    #[inline]
    pub(super) fn test(&mut self, block: &T, join: impl FnOnce(&T, &T) -> T) -> bool {
        let next = match &self.value {
            Some(prev) => join(prev, block),
            None => block.clone(),
        };
        if (self.predicate)(&next) {
            return true;
        }
        self.value = Some(next);
        false
    }
}

// Visit the largest aligned blocks from left to right, then descend just once.
// The second argument tells a lazy tree when to push the parent before testing
// its left child. The initial blocks already have their boundary paths pushed.
#[inline]
pub(super) fn search_blocks(
    base: usize,
    range: Range<usize>,
    mut test: impl FnMut(usize, bool) -> bool,
) -> usize {
    let mut l = base + range.start;
    let r = base + range.end;
    while l < r {
        let height = l.trailing_zeros().min((r - l).ilog2());
        let mut v = l >> height;
        if test(v, false) {
            for _ in 0..height {
                v *= 2;
                if !test(v, true) {
                    v += 1;
                }
            }
            return v - base;
        }
        l += 1 << height;
    }
    range.end
}
