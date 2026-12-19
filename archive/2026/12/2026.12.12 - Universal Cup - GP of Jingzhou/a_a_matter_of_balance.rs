use algo_lib::collections::fx_hash_map::FxHashMap;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::geometry::point::PointT;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

type Point = PointT<i64>;

#[derive(Clone, Copy, Debug)]
struct Event {
    dir: Point,
    idx: usize,
    delta: i64,
}

fn solve_one_side(p: Point, q: Point, a: &[Point]) -> i64 {
    let mut res = 0;
    let mut events_p = vec![];
    let mut events_q = vec![];
    let mut total_below = 0;
    for i in 0..a.len() {
        let v = a[i];
        if Point::vect_mul(&p, &q, &v) > 0 {
            events_p.push(Event {
                dir: v - p,
                idx: i,
                delta: 0,
            });
            events_q.push(Event {
                dir: v - q,
                idx: i,
                delta: 0,
            });
        } else {
            total_below += 1;
            events_p.push(Event {
                dir: p - v,
                idx: usize::MAX,
                delta: -1,
            });
            events_q.push(Event {
                dir: q - v,
                idx: usize::MAX,
                delta: -1,
            });
        }
    }
    let cmp = |a: &Event, b: &Event| Point::vect_mul2(&a.dir, &b.dir).cmp(&0).reverse();
    events_p.sort_by(cmp);
    events_q.sort_by(cmp);
    let mut cur_below = total_below;
    let mut right = FxHashMap::default();
    for &ev in events_q.iter() {
        if ev.idx == usize::MAX {
            cur_below += ev.delta;
        } else {
            right.insert(ev.idx, cur_below);
        }
    }
    cur_below = total_below;
    for &ev in events_p.iter() {
        if ev.idx == usize::MAX {
            cur_below += ev.delta;
        } else {
            let right_below = right[&ev.idx];
            let mid_below = cur_below - right_below;
            let left_below = total_below - mid_below - right_below;
            res += (left_below + right_below) * mid_below;
        }
    }

    res
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let p = Point::new(input.i64(), input.i64());
        let q = Point::new(input.i64(), input.i64());
        let mut a = vec![];
        for _ in 0..n {
            a.push(Point::new(input.i64(), input.i64()));
        }
        let res = solve_one_side(p, q, &a) + solve_one_side(q, p, &a);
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
    const PROBLEM_NAME: &str = "a_a_matter_of_balance";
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
    let mut output = algo_lib::io::output::Output::new_stdout();
    run(input, output);
}
