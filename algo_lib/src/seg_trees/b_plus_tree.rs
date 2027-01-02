//! An editable sequence with range aggregates and lazy updates. Positions are
//! zero-based. Insertions go before the given position, including at the end.
//!
//! ```
//! use algo_lib::seg_trees::{b_plus_tree::BPlusTree, lazy_seg_tree_add_sum::Node};
//!
//! let mut tree = BPlusTree::new();
//! for x in [3, 1, 4, 2] {
//!     tree.insert(tree.len(), Node::new(x));
//! }
//! tree.update(1..3, 2); // [3, 3, 6, 2]
//! assert_eq!(tree.query(1..3).unwrap().sum, 9);
//! assert_eq!(tree.first_true(1.., |p| p.sum >= 7), 2);
//! tree.splice(1, |[a, b]| [Node::new(a.sum + b.sum)]); // [3, 9, 2]
//! assert_eq!(tree.remove(1).sum, 9);
//! assert_eq!(tree.all().unwrap().sum, 5);
//! ```

use crate::seg_trees::prefix_search::{bounds, Prefix};
use crate::seg_trees::seg_tree_trait::SegTreeNode;
use std::ops::{Range, RangeBounds};

/// A B+ tree indexed by position. Each non-root block is at least half full.
/// With constant-time node operations, reads and edits take O(log n), and
/// `len` and `all` take O(1). A splice costs O(log n) per removed or inserted item.
pub struct BPlusTree<T: SegTreeNode> {
    root: Block<T>,
    context: T::Context,
}

struct Block<T: SegTreeNode> {
    len: usize,
    value: T,
    lazy: Option<T::Update>,
    items: Items<T>,
}

enum Items<T: SegTreeNode> {
    Leaf(Vec<T>),
    Branch(Vec<Block<T>>),
}

enum Edit<T> {
    Insert(T),
    Remove,
    Set(T),
}

const LEAF: usize = 48;
const FANOUT: usize = 12;

impl<T: SegTreeNode> BPlusTree<T> {
    pub fn new() -> Self
    where
        T::Context: Default,
    {
        Self::new_with_context(T::Context::default())
    }

    pub fn new_with_context(context: T::Context) -> Self {
        Self {
            root: Block::new(Items::Leaf(Vec::new()), &context),
            context,
        }
    }

    pub fn len(&self) -> usize {
        self.root.len
    }

    pub fn all(&self) -> Option<&T> {
        (self.len() != 0).then_some(&self.root.value)
    }

    pub fn insert(&mut self, pos: usize, value: T) {
        assert!(pos <= self.len());
        self.root.edit(pos, Edit::Insert(value), &self.context);
        if let Some(right) = self.root.split(&self.context) {
            let left = std::mem::replace(
                &mut self.root,
                Block::new(Items::Leaf(vec![]), &self.context),
            );
            self.root = Block::new(Items::Branch(vec![left, right]), &self.context);
        }
    }

    pub fn remove(&mut self, pos: usize) -> T {
        assert!(pos < self.len());
        let old = self.root.edit(pos, Edit::Remove, &self.context).unwrap();
        if let Items::Branch(children) = &mut self.root.items {
            if children.len() == 1 {
                self.root = children.pop().unwrap();
            }
        }
        old
    }

    pub fn update_point(&mut self, pos: usize, value: T) {
        assert!(pos < self.len());
        self.root.edit(pos, Edit::Set(value), &self.context);
    }

    /// Replace K consecutive elements starting at pos. K is inferred from the pattern.
    pub fn splice<const K: usize, I: IntoIterator<Item = T>>(
        &mut self,
        pos: usize,
        f: impl FnOnce([T; K]) -> I,
    ) {
        assert!(pos <= self.len() && K <= self.len() - pos);
        let old = std::array::from_fn(|_| self.remove(pos));
        for (i, value) in f(old).into_iter().enumerate() {
            self.insert(pos + i, value);
        }
    }

    pub fn update(&mut self, range: impl RangeBounds<usize>, update: T::Update) {
        let range = bounds(range, self.len());
        if !range.is_empty() {
            self.root.update(range, &update, &self.context);
        }
    }

    pub fn get(&mut self, pos: usize) -> T {
        assert!(pos < self.len());
        self.query(pos..pos + 1).unwrap()
    }

    /// Left-to-right aggregate, or None for an empty range.
    pub fn query(&mut self, range: impl RangeBounds<usize>) -> Option<T> {
        let range = bounds(range, self.len());
        let mut result = None;
        self.root.visit(0, &range, &mut |block| {
            result = Some(match &result {
                None => block.clone(),
                Some(prev) => T::join_nodes(prev, block, &self.context),
            });
            false
        });
        result
    }

    /// For `l..r`, return the first zero-based position `i` in that range where
    /// `pred` holds for the whole prefix `l..=i`. Return `r` if there is no match.
    /// The predicate must stay true as the prefix grows. Empty prefixes are never tested.
    pub fn first_true(
        &mut self,
        range: impl RangeBounds<usize>,
        pred: impl FnMut(&T) -> bool,
    ) -> usize {
        let range = bounds(range, self.len());
        let mut prefix = Prefix::new(pred);
        self.root.visit(0, &range, &mut |block| {
            prefix.test(block, |a, b| T::join_nodes(a, b, &self.context))
        })
    }
}

impl<T: SegTreeNode> Block<T> {
    fn new(items: Items<T>, ctx: &T::Context) -> Self {
        let mut block = Self {
            len: 0,
            value: T::default(),
            lazy: None,
            items,
        };
        block.pull(ctx);
        block
    }

    fn pull(&mut self, ctx: &T::Context) {
        let mut value = None;
        let mut add = |x: &T| {
            value = Some(match &value {
                None => x.clone(),
                Some(prev) => T::join_nodes(prev, x, ctx),
            });
        };
        self.len = match &self.items {
            Items::Leaf(items) => {
                items.iter().for_each(add);
                items.len()
            }
            Items::Branch(children) => {
                let mut len = 0;
                for child in children {
                    add(&child.value);
                    len += child.len;
                }
                len
            }
        };
        self.value = value.unwrap_or_default();
    }

    fn apply(&mut self, update: &T::Update) {
        T::apply_update(&mut self.value, update);
        match &mut self.lazy {
            Some(prev) => T::join_updates(prev, update),
            None => self.lazy = Some(update.clone()),
        }
    }

    fn push(&mut self) {
        if let Some(update) = self.lazy.take() {
            match &mut self.items {
                Items::Leaf(items) => items.iter_mut().for_each(|x| T::apply_update(x, &update)),
                Items::Branch(children) => children.iter_mut().for_each(|c| c.apply(&update)),
            }
        }
    }

    // Consume whole blocks in order. If test succeeds, descend to the first matching leaf.
    fn visit(
        &mut self,
        mut start: usize,
        range: &Range<usize>,
        test: &mut impl FnMut(&T) -> bool,
    ) -> usize {
        if range.is_empty() || start >= range.end || start + self.len <= range.start {
            return range.end;
        }
        if range.start <= start && start + self.len <= range.end {
            if !test(&self.value) {
                return range.end;
            }
            if self.len == 1 {
                return start;
            }
        }
        self.push();
        match &mut self.items {
            Items::Leaf(items) => {
                for i in range.start.saturating_sub(start)..items.len().min(range.end - start) {
                    if test(&items[i]) {
                        return start + i;
                    }
                }
            }
            Items::Branch(children) => {
                for child in children {
                    let pos = child.visit(start, range, test);
                    if pos != range.end {
                        return pos;
                    }
                    start += child.len;
                    if start >= range.end {
                        break;
                    }
                }
            }
        }
        range.end
    }

    fn update(&mut self, range: Range<usize>, update: &T::Update, ctx: &T::Context) {
        if range == (0..self.len) {
            self.apply(update);
            return;
        }
        self.push();
        match &mut self.items {
            Items::Leaf(items) => {
                for x in &mut items[range] {
                    T::apply_update(x, update);
                }
            }
            Items::Branch(children) => {
                let mut start = 0;
                for child in children {
                    if start >= range.end {
                        break;
                    }
                    if start + child.len > range.start {
                        let l = range.start.saturating_sub(start);
                        let r = child.len.min(range.end - start);
                        child.update(l..r, update, ctx);
                    }
                    start += child.len;
                }
            }
        }
        self.pull(ctx);
    }

    fn edit(&mut self, mut pos: usize, edit: Edit<T>, ctx: &T::Context) -> Option<T> {
        self.push();
        let old = match &mut self.items {
            Items::Leaf(items) => match edit {
                Edit::Set(x) => Some(std::mem::replace(&mut items[pos], x)),
                Edit::Remove => Some(items.remove(pos)),
                Edit::Insert(x) => {
                    items.insert(pos, x);
                    None
                }
            },
            Items::Branch(children) => {
                let mut i = 0;
                while i + 1 < children.len() && pos >= children[i].len {
                    pos -= children[i].len;
                    i += 1;
                }
                let old = children[i].edit(pos, edit, ctx);
                if let Some(right) = children[i].split(ctx) {
                    children.insert(i + 1, right);
                } else if children[i].underfull() {
                    // Both siblings must materialize their own tags before moving entries.
                    let j = i.min(children.len() - 2);
                    let (left, right) = children.split_at_mut(j + 1);
                    if left[j].repair(&mut right[0], ctx) {
                        children.remove(j + 1);
                    }
                }
                old
            }
        };
        self.pull(ctx);
        old
    }

    fn split(&mut self, ctx: &T::Context) -> Option<Self> {
        let right = match &mut self.items {
            Items::Leaf(items) if items.len() > LEAF => Items::Leaf(items.split_off(LEAF / 2)),
            Items::Branch(children) if children.len() > FANOUT => {
                Items::Branch(children.split_off(FANOUT / 2))
            }
            _ => return None,
        };
        self.pull(ctx);
        Some(Self::new(right, ctx))
    }

    fn underfull(&self) -> bool {
        match &self.items {
            Items::Leaf(items) => items.len() < LEAF / 2,
            Items::Branch(children) => children.len() < FANOUT / 2,
        }
    }

    // Merge if the two blocks fit, otherwise borrow one entry from the fuller block.
    // Return true if the right block should be removed.
    fn repair(&mut self, right: &mut Self, ctx: &T::Context) -> bool {
        fn balance<U>(a: &mut Vec<U>, b: &mut Vec<U>, capacity: usize) -> bool {
            if a.len() + b.len() <= capacity {
                a.append(b);
                return true;
            }
            if a.len() < b.len() {
                a.push(b.remove(0));
            } else {
                b.insert(0, a.pop().unwrap());
            }
            false
        }
        self.push();
        right.push();
        let merged = match (&mut self.items, &mut right.items) {
            (Items::Leaf(a), Items::Leaf(b)) => balance(a, b, LEAF),
            (Items::Branch(a), Items::Branch(b)) => balance(a, b, FANOUT),
            _ => unreachable!(),
        };
        self.pull(ctx);
        if !merged {
            right.pull(ctx);
        }
        merged
    }
}
