use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::seg_trees::b_plus_tree::BPlusTree;
use algo_lib::seg_trees::seg_tree_trait::SegTreeNode;

#[derive(Clone, Copy, Default)]
struct Boundary {
    x0: i64,
    speed: i64,
}

impl Boundary {
    fn at(self, t: i64) -> i64 {
        self.x0 + self.speed * t
    }
}

// A leaf represents all integer basket positions in [left(t), right(t)).
// At each boundary the higher score expands into the lower one.
#[derive(Clone, Copy, Default)]
struct Segment {
    left: Boundary,
    right: Boundary,
    best: i32,
    // Twice the time when the ends meet, including half-integer times.
    disappears: i64,
}

impl Segment {
    fn new(left: Boundary, right: Boundary, best: i32) -> Self {
        let disappears = if left.speed == 1 && right.speed == -1 {
            right.x0 - left.x0
        } else {
            i64::MAX
        };
        Self {
            left,
            right,
            best,
            disappears,
        }
    }
}

impl SegTreeNode for Segment {
    type Update = i32;
    type Context = ();

    // Keep the outer boundaries for position searches and the earliest
    // disappearance in the block for the next event.
    fn join_nodes(l: &Self, r: &Self, _: &()) -> Self {
        Self {
            left: l.left,
            right: r.right,
            best: l.best.max(r.best),
            disappears: l.disappears.min(r.disappears),
        }
    }

    fn apply_update(node: &mut Self, add: &i32) {
        // Adding to the entire block preserves all internal comparisons.
        node.best += add;
    }

    fn join_updates(current: &mut i32, add: &i32) {
        *current += add;
    }
}

type Segments = BPlusTree<Segment>;

// Segments i-1 and i meet. The winner keeps widening along its boundary.
fn meet(tree: &mut Segments, i: usize) {
    let l = tree.get(i - 1);
    let r = tree.get(i);
    if l.best == r.best {
        tree.remove(i);
        tree.update_point(i - 1, Segment::new(l.left, r.right, l.best));
    } else if l.best > r.best {
        tree.update_point(i, Segment::new(l.right, r.right, r.best));
    } else {
        tree.update_point(i - 1, Segment::new(l.left, r.left, l.best));
    }
}

fn advance(tree: &mut Segments, t: i64) {
    loop {
        let when = tree.all().unwrap().disappears;
        if when > 2 * t {
            break;
        }
        let i = tree.first_true(.., |s| s.disappears == when);
        tree.remove(i);
        meet(tree, i);
    }
}

// Return the index of the segment starting at x and whether the boundary
// already existed. A new cut moves outwards from the fruit's interval.
fn split(tree: &mut Segments, t: i64, x: i64, speed: i64) -> (usize, bool) {
    let i = tree.first_true(.., |s| s.right.at(t) >= x);
    let s = tree.get(i);
    if s.right.at(t) == x {
        return (i + 1, true);
    }
    let cut = Boundary {
        x0: x - speed * t,
        speed,
    };
    tree.update_point(i, Segment::new(s.left, cut, s.best));
    tree.insert(i + 1, Segment::new(cut, s.right, s.best));
    (i + 1, false)
}

fn solve_case(a: &[i64], times: &[i64], s: i64) -> i32 {
    let mut fruits: Vec<_> = times.iter().copied().zip(a.iter().copied()).collect();
    fruits.sort_unstable();

    let mut tree = Segments::new();
    let left = Boundary {
        x0: i64::MIN,
        speed: 0,
    };
    let right = Boundary {
        x0: i64::MAX,
        speed: 0,
    };
    tree.insert(0, Segment::new(left, right, 0));
    // Each fruit creates at most two segments, so there are O(n) removals.
    for (t, x) in fruits {
        advance(&mut tree, t);
        // The basket [p, p+s] catches x exactly for p in [x-s, x+1).
        let (l, old_l) = split(&mut tree, t, x - s, -1);
        let (r, old_r) = split(&mut tree, t, x + 1, 1);
        tree.update(l..r, 1);
        // A +1 can turn an existing boundary into a tie. Merge right first
        // so that the index of the left boundary stays valid.
        if old_r {
            meet(&mut tree, r);
        }
        if old_l {
            meet(&mut tree, l);
        }
    }
    tree.all().unwrap().best
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let s = input.i64();
        let a = input.vec::<i64>(n);
        let times = input.vec::<i64>(n);
        let ans = solve_case(&a, &times, s);
        out.println(ans);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "h_ii";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "2");
    // run_stress(stress);
    // run_locally(run);
    // run_dragon(solve, "W", 1..2);
}
//END MAIN

#[cfg(not(feature = "local"))]
fn main() {
    let input = algo_lib::io::input::Input::new_stdin();
    let output = algo_lib::io::output::Output::new_stdout();
    run(input, output);
}
