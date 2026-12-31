use algo_lib::misc::rand::Random;
use algo_lib::seg_trees::{
    b_plus_tree::BPlusTree,
    bottom_up_seg_tree::BottomUpSegTree,
    fenwick::Fenwick,
    lazy_seg_tree::SegTree,
    lazy_seg_tree_add_sum::Node,
    optimized_seg_tree::OptimizedSegTree,
    simple_seg_tree::SimpleSegTree,
    treap::{NodeRef, Treap},
};

#[test]
fn prefix_positions() {
    for n in 1..=20 {
        let mut a: Vec<usize> = (0..n).map(|i| i % 4).collect();
        let init = |i: usize| Node::new(a[i]);
        let mut lazy = SegTree::new(n, init);
        let mut opt = OptimizedSegTree::new(n, init);
        let mut tree = BPlusTree::new();
        let mut treap = Treap::new();
        let mut root = NodeRef::NULL;
        for i in 0..n {
            tree.insert(i, init(i));
            treap.insert(&mut root, i, init(i));
        }
        for range in [0..n, n / 3..n - n / 4] {
            lazy.update(range.clone(), 1);
            opt.update(range.clone(), 1);
            tree.update(range.clone(), 1);
            treap.update(&mut root, range.clone(), &1);
            for x in &mut a[range] {
                *x += 1;
            }
        }
        let mut fw = Fenwick::new(n);
        for (i, &x) in a.iter().enumerate() {
            fw.add(i, x);
        }
        let bottom = BottomUpSegTree::new(n, |i| Node::new(a[i]));
        let simple = SimpleSegTree::new(n, |i| a[i], |x, y| x + y);
        for l in 0..=n {
            for r in l..=n {
                for k in 0..=a[l..r].iter().sum::<usize>() + 1 {
                    let mut sum = 0;
                    let expected = (l..r)
                        .find(|&i| {
                            sum += a[i];
                            sum >= k
                        })
                        .unwrap_or(r);
                    let pred = |p: &Node<usize>| p.sum >= k;
                    assert_eq!(fw.first_true(l..r, |x| x >= k), expected);
                    assert_eq!(simple.first_true(l..r, |&x| x >= k), expected);
                    assert_eq!(bottom.first_true(l..r, pred), expected);
                    assert_eq!(lazy.first_true(l..r, pred), expected);
                    assert_eq!(opt.first_true(l..r, pred), expected);
                    assert_eq!(tree.first_true(l..r, pred), expected);
                    assert_eq!(treap.first_true(root, l..r, pred), expected);
                }
            }
        }
    }
}

#[test]
fn ordered_folds() {
    for n in 0..70 {
        let mut st = SimpleSegTree::new(n, |_| String::new(), |a, b| a.clone() + b);
        let s: String = (0..n).map(|i| (b'a' + (i % 26) as u8) as char).collect();
        for i in 0..n {
            st.update_point(i, s[i..=i].to_owned());
        }
        for l in 0..=n {
            assert_eq!(st.first_true(l..l, |_| panic!()), l);
            for r in l + 1..=n {
                assert_eq!(st.get(l..r), &s[l..r]);
                let m = (l + r) / 2;
                assert_eq!(
                    st.first_true(l..r, |p| {
                        assert!(s[l..r].starts_with(p));
                        p.len() > m - l
                    }),
                    m
                );
            }
        }
    }
}

#[test]
fn b_plus_tree_edits() {
    use algo_lib::seg_trees::lazy_seg_tree_set_sum::Node;
    let mut rng = Random::new(123);
    let mut tree = BPlusTree::new();
    let mut a = vec![];
    for step in 0..12_000 {
        let x = rng.gen_range(0..100);
        if step < 6000 {
            let i = rng.gen_range(0..a.len() + 1);
            tree.insert(i, Node { sum: x, len: 1 });
            a.insert(i, x);
        } else {
            let i = rng.gen_index(&a);
            assert_eq!(tree.remove(i).sum, a.remove(i));
        }
        assert_eq!(tree.len(), a.len());
        if a.is_empty() {
            break;
        }
        let range = rng.gen_nonempty_range(a.len());
        if step % 3 == 0 {
            tree.update(range.clone(), x);
            a[range].fill(x);
        } else if step % 3 == 1 {
            let i = range.start;
            tree.update_point(i, Node { sum: x, len: 1 });
            a[i] = x;
            assert_eq!(tree.get(i).sum, x);
        } else {
            let k = rng.gen_range(0..100_000);
            let mut sum = 0;
            let expected = range
                .clone()
                .find(|&i| {
                    sum += a[i];
                    sum >= k
                })
                .unwrap_or(range.end);
            assert_eq!(tree.first_true(range.clone(), |p| p.sum >= k), expected);
            assert_eq!(
                tree.query(range.clone()).unwrap().sum,
                a[range].iter().sum::<i32>()
            );
        }
        assert_eq!(tree.all().unwrap().sum, a.iter().sum::<i32>());
    }
    assert!(tree.all().is_none());
    assert!(tree.query(..).is_none());
    assert_eq!(tree.first_true(.., |_| panic!()), 0);
}

#[test]
fn simple_tree_long_paths() {
    use std::cell::Cell;

    const H: usize = 16;
    const N: usize = 1 << H;
    let joins = Cell::new(0);
    let mut st = SimpleSegTree::new(
        N,
        |_| 1usize,
        |a, b| {
            joins.set(joins.get() + 1);
            a + b
        },
    );
    assert_eq!(joins.get(), N - 1);
    joins.set(0);
    assert_eq!(st.get(1..N - 1), N - 2);
    assert!(joins.get() < 2 * (H - 1));
    let mut checks = 0;
    assert_eq!(
        st.first_true(1.., |&sum| {
            checks += 1;
            sum == N - 1
        }),
        N - 1
    );
    assert!(checks < 2 * H);
    joins.set(0);
    st.update_point(N - 1, 0);
    assert_eq!(joins.get(), H);
    assert_eq!(st.first_true(1.., |&sum| sum == N - 1), N);
}
