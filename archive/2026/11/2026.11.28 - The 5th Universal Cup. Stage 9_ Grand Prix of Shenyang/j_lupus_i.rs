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
}

impl Node {
    fn new(v: u64) -> Self {
        let mut res = Self {
            or: vec![0; M],
            and: vec![u64::MAX; M],
        };
        let cnt = v.count_ones() as usize;
        res.or[cnt] = v;
        res.and[cnt] = v;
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
        };
        for i in 0..M {
            res.or[i] = l.or[i] | r.or[i];
            res.and[i] = l.and[i] & r.and[i];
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

    let mut suf_and = vec![0; M];

    for _ in 0..q {
        let l = input.usize() - 1;
        let r = input.usize();
        let node = st.get(l..r);
        suf_and[M - 1] = node.and[M - 1];
        for i in (0..M - 1).rev() {
            suf_and[i] = suf_and[i + 1] & node.and[i];
        }
        let mut res = 0;
        let mut pref_or = 0;
        for i in 0..M {
            pref_or |= node.or[i];
            if node.or[i] == node.and[i] {
                if pref_or == suf_and[i] && pref_or == node.or[i] {
                    res += 1;
                }
            }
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
    const PROBLEM_NAME: &str = "j_lupus_i";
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
