#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::seg_trees::bottom_up_seg_tree::BottomUpSegTree;
use algo_lib::seg_trees::seg_tree_trait::SegTreeNode;

const M: usize = 61;

#[derive(Clone, Default)]
struct Node {
    or: Vec<u64>,
    and: Vec<u64>,
    cnt: Vec<u32>,
}

impl Node {
    fn new(v: u64) -> Self {
        let mut res = Self {
            or: vec![0; M],
            and: vec![u64::MAX; M],
            cnt: vec![0; M],
        };
        let cnt = v.count_ones() as usize;
        res.or[cnt] = v;
        res.and[cnt] = v;
        res.cnt[cnt] = 1;
        res
    }
}

impl SegTreeNode for Node {
    fn join_nodes(l: &Self, r: &Self, context: &Self::Context) -> Self {
        if l.or.is_empty() {
            return r.clone();
        }
        if r.or.is_empty() {
            return l.clone();
        }
        let mut res = Self {
            or: vec![0; M],
            and: vec![0; M],
            cnt: vec![0; M],
        };
        for i in 0..M {
            res.or[i] = l.or[i] | r.or[i];
            res.and[i] = l.and[i] & r.and[i];
            res.cnt[i] = l.cnt[i] + r.cnt[i];
        }
        res
    }

    fn apply_update(node: &mut Self, update: &Self::Update) {
        todo!()
    }

    fn join_updates(current: &mut Self::Update, add: &Self::Update) {
        todo!()
    }

    type Update = ();

    type Context = ();
}

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let _m = input.usize();
    let q = input.usize();
    let a = input.vec::<u64>(n);

    let st = BottomUpSegTree::new(n, |pos| Node::new(a[pos]));

    let mut suf_and = vec![u64::MAX; M + 1];

    let mut good_splits = vec![false; M + 1];

    for _ in 0..q {
        let l = input.usize() - 1;
        let r = input.usize();
        let pos = input.usize() - 1;
        let node = st.get(l..r);
        for i in (0..M).rev() {
            suf_and[i] = suf_and[i + 1] & node.and[i];
        }
        let mut pref_or = 0;
        good_splits[0] = true;
        for i in 0..M {
            pref_or |= node.or[i];
            let suf_and = suf_and[i + 1];

            good_splits[i + 1] = (pref_or & suf_and) == pref_or;
        }

        let my_cnt = a[pos].count_ones() as usize;
        let mut first_good_split = my_cnt;
        while !good_splits[first_good_split] {
            first_good_split -= 1;
        }
        let mut last_good_split = my_cnt + 1;
        while !good_splits[last_good_split] {
            last_good_split += 1;
        }

        let mut res = 0;
        for i in first_good_split..last_good_split {
            res += node.cnt[i];
        }

        out.println(res);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "k_lupus_ii";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "1");
    // run_stress(stress);
    // run_locally(run);
    // run_dragon(solve, "W", 1..2);
}
//END MAIN

#[cfg(not(feature = "local"))]
fn main() {
    let input = algo_lib::io::input::Input::new_stdin();
    let mut output = algo_lib::io::output::Output::new_stdout();
    run(input, output);
}
