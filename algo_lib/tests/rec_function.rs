#![forbid(unsafe_code)]

use algo_lib::misc::rec_function::Rec;

#[test]
fn all_argument_counts() {
    macro_rules! check {
        ($($arg:ident),*) => {{
            let mut calls = 0;
            let mut dfs = Rec(|dfs, ($($arg,)*)| {
                calls += 1;
                if calls % 2 == 1 {
                    dfs($($arg,)*)
                } else {
                    0 $(+ $arg)*
                }
            });
            assert_eq!(dfs($($arg,)*), 0 $(+ $arg)*);
            assert_eq!(dfs($($arg + 1,)*), 0 $(+ ($arg + 1))*);
            assert_eq!(calls, 4);
        }};
    }
    let (a, b, c, d, e, f, g, h, i) = (1, 2, 3, 4, 5, 6, 7, 8, 9);
    check!();
    check!(a);
    check!(a, b);
    check!(a, b, c);
    check!(a, b, c, d);
    check!(a, b, c, d, e);
    check!(a, b, c, d, e, f);
    check!(a, b, c, d, e, f, g);
    check!(a, b, c, d, e, f, g, h);
    check!(a, b, c, d, e, f, g, h, i);
}

#[test]
fn captures_across_calls() {
    let g = [vec![1, 2], vec![0, 3], vec![0], vec![1]];
    let mut order = vec![];
    let mut size = vec![0; g.len()];
    let mut dfs = Rec(|dfs, (v, p)| {
        order.push(v);
        size[v] = 1;
        for &to in &g[v] {
            if to != p {
                dfs(to, v);
                size[v] += size[to];
            }
        }
    });
    for root in [0, 1] {
        dfs(root, root);
    }
    assert_eq!(order, [0, 1, 3, 2, 1, 0, 2, 3]);
    assert_eq!(size, [2, 4, 1, 1]);
}

#[test]
fn mixed_argument_types() {
    let mut calls = 0;
    let mut append = Rec(|f, (s, n, mut out): (&str, usize, String)| {
        calls += 1;
        if n == 0 {
            return out;
        }
        out.push_str(s);
        f(&s[1..], n - 1, out)
    });
    assert_eq!(append("abc", 2, String::new()), "abcbc");
    assert_eq!(append("xy", 1, String::from("z")), "zxy");
    assert_eq!(calls, 5);
}

#[test]
fn parent_and_subtree_size() {
    let g = [vec![1, 2], vec![0, 3], vec![0], vec![1]];
    let mut prev = vec![0; g.len()];
    let size = Rec(|dfs, (v, p)| -> usize {
        prev[v] = p;
        let mut size = 1;
        for &to in &g[v] {
            if to != p {
                size += dfs(to, v);
            }
        }
        size
    })(0, 0);
    assert_eq!(size, 4);
    assert_eq!(prev, [0, 0, 0, 1]);
}

#[test]
fn countdown() {
    let mut path = vec![];
    let mut countdown = Rec(|dfs, (n,)| {
        path.push(n);
        if n > 0 {
            dfs(n - 1);
        }
    });
    countdown(3);
    countdown(1);
    assert_eq!(path, [3, 2, 1, 0, 1, 0]);
}
