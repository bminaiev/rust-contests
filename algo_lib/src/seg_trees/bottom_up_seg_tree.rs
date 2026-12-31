//! ```
//! use algo_lib::seg_trees::{bottom_up_seg_tree::BottomUpSegTree, lazy_seg_tree_add_sum::Node};
//! let st = BottomUpSegTree::new(5, |_| Node::new(2));
//! assert_eq!(st.first_true(1.., |p| p.sum >= 5), 3);
//! ```

use super::prefix_search::{bounds, search_blocks, Prefix};
use std::ops::{Range, RangeBounds};

use crate::seg_trees::seg_tree_trait::SegTreeNode;

pub struct BottomUpSegTree<Node: SegTreeNode> {
    n: usize,
    len: usize,
    nodes: Vec<Node>,
    context: Node::Context,
}

impl<Node: SegTreeNode> BottomUpSegTree<Node> {
    pub fn new(start_n: usize, f: impl Fn(usize) -> Node) -> Self
    where
        Node::Context: Default,
    {
        let n = start_n.next_power_of_two();
        let mut res = Self {
            n,
            len: start_n,
            nodes: vec![Node::default(); 2 * n],
            context: Default::default(),
        };
        for i in 0..start_n {
            res.nodes[n + i] = f(i);
        }
        for i in (1..n).rev() {
            res.nodes[i] = Node::join_nodes(&res.nodes[2 * i], &res.nodes[2 * i + 1], &res.context);
        }
        res
    }

    pub fn update_point(&mut self, pos: usize, v: Node) {
        let mut i = pos + self.n;
        self.nodes[i] = v;
        while i > 1 {
            i /= 2;
            self.nodes[i] =
                Node::join_nodes(&self.nodes[2 * i], &self.nodes[2 * i + 1], &self.context);
        }
    }

    pub fn get_root(&self) -> &Node {
        &self.nodes[1]
    }

    /// For `l..r`, return the first zero-based position `i` in that range where
    /// `pred` holds for the aggregate of `l..=i`. Return `r` if there is no match.
    /// The predicate must stay true as the prefix grows. Empty prefixes are never tested.
    pub fn first_true(
        &self,
        range: impl RangeBounds<usize>,
        pred: impl FnMut(&Node) -> bool,
    ) -> usize {
        let mut prefix = Prefix::new(pred);
        search_blocks(self.n, bounds(range, self.len), |v, _| {
            prefix.test(&self.nodes[v], |a, b| Node::join_nodes(a, b, &self.context))
        })
    }

    pub fn get(&self, range: Range<usize>) -> Node {
        let mut l = range.start + self.n;
        let mut r = range.end + self.n;
        let mut res_l = Node::default();
        let mut res_r = Node::default();
        while l < r {
            if l & 1 != 0 {
                res_l = Node::join_nodes(&res_l, &self.nodes[l], &self.context);
                l += 1;
            }
            if r & 1 != 0 {
                r -= 1;
                res_r = Node::join_nodes(&self.nodes[r], &res_r, &self.context);
            }
            l /= 2;
            r /= 2;
        }
        Node::join_nodes(&res_l, &res_r, &self.context)
    }
}
