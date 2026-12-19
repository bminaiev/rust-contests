use std::cmp::Ordering;

#[allow(unused)]
use algo_lib::dbg;
use algo_lib::geometry::convex_hull::convex_hull;
use algo_lib::geometry::point::PointT;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

type Point = PointT<i64>;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize() * 2;
        let mut a = vec![];
        for _ in 0..n {
            let x = input.i64();
            let y = input.i64();
            a.push(Point::new(x, y));
        }
        let hull = convex_hull(&a);
        let res = n * (n - 1);
        let mut on_hull = vec![false; n];
        for i in 0..n {
            if hull.contains(&a[i]) {
                on_hull[i] = true;
            }
        }
        let mut bad = 0;
        for &center in hull.iter() {
            let mut rest = vec![];
            for i in 0..n {
                if a[i] == center {
                    continue;
                }
                rest.push((a[i] - center, on_hull[i]));
            }
            rest.sort_by(|(p1, _on1), (p2, _on2)| {
                let s = Point::vect_mul2(p1, p2);
                if s < 0 {
                    Ordering::Less
                } else if s > 0 {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            });
            let mut cnt_to_right = 0;
            for (p, on) in rest.iter() {
                if *on {
                    if cnt_to_right % 2 == 1 {
                        bad += 1;
                    }
                }
                cnt_to_right += 1;
            }
        }
        out.println((res - bad) / 2);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "h";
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
