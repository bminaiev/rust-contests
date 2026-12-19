use std::f64::consts::PI;

use algo_lib::collections::array_2d::Array2D;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::geometry::point::PointT;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rand::Random;

type Point = PointT<i64>;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let mut a = vec![];
        for _ in 0..n {
            let x = input.i64();
            let y = input.i64();
            a.push(Point::new(x, y));
        }
        // let res = solve_stupid(&a);
        out.println((n - 1) / 2);
    }
}

const BOUND: i64 = 100;

fn sort_angles(a: &[f64]) -> usize {
    let n = a.len();
    assert!(n >= 3);
    // dp[last][mask] -> cnt_cycles
    let mut dp = Array2D::new(i32::MIN / 2, n, 1 << n);
    dp[0][0] = 0;
    for mask in 0..(1 << n) {
        for last in 0..n {
            if dp[last][mask] < 0 {
                continue;
            }
            for next in 0..n {
                if mask & (1 << next) != 0 {
                    continue;
                }
                let nmask = mask | (1 << next);
                let mut cnt_cycles = dp[last][mask];
                let cur_angle = a[last];
                let next_angle = a[next];
                if next_angle > cur_angle {
                    if next_angle > cur_angle + PI {
                        continue;
                    }
                } else {
                    cnt_cycles += 1;
                    let mx = cur_angle - PI;
                    if next_angle > mx {
                        continue;
                    }
                }
                dp[next][nmask] = dp[next][nmask].max(cnt_cycles);
            }
        }
    }
    let res = dp[0][(1 << n) - 1];
    if res < 0 {
        return 0;
    }
    res as usize
}

fn fix(a: f64) -> f64 {
    if a < 0.0 {
        a + 2.0 * std::f64::consts::PI
    } else {
        a
    }
}

fn solve_stupid(a: &[Point]) -> usize {
    let mut rnd = Random::new(123123);
    let mut res = 0;
    let n = a.len();
    let need_res = (n - 1) / 2;
    for _ in 0..1000 {
        let q = Point::new(rnd.gen_range(-BOUND..BOUND), rnd.gen_range(-BOUND..BOUND));
        let mut ok = true;
        for i in 0..n {
            for j in i + 1..n {
                if Point::vect_mul(&a[i], &a[j], &q) == 0 {
                    ok = false;
                }
            }
        }
        if !ok {
            continue;
        }
        let mut angles = vec![];
        for i in 0..n {
            let dx = a[i].x - q.x;
            let dy = a[i].y - q.y;
            let ang = f64::atan2(dy as f64, dx as f64);
            angles.push(fix(ang));
        }
        angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
        res = res.max(sort_angles(&angles));
    }
    res
}

fn stress() {
    for it in 1.. {
        dbg!(it);
        let mut rnd = Random::new(it);
        let n = rnd.gen_range(3..18);
        let mut points = vec![];

        for _ in 0..n {
            points.push(Point::new(
                rnd.gen_range(-BOUND..BOUND),
                rnd.gen_range(-BOUND..BOUND),
            ));
        }
        for p in points.iter() {
            dbg!(p);
        }
        let mut ok = true;
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    if Point::vect_mul(&points[i], &points[j], &points[k]) == 0 {
                        ok = false;
                    }
                }
            }
        }
        if !ok {
            continue;
        }
        let res = solve_stupid(&points);
        dbg!(n, res);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "g_winding_number";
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
