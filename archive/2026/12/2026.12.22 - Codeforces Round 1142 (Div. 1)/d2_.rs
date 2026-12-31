use std::collections::HashSet;

#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn generate(a: i128, b: i128, coefs: &[(i128, i128, i128)]) -> Vec<i128> {
    let mut res = vec![];
    for (c1, c2, c3) in coefs.iter() {
        let val = c1 * a + c2 * b + c3;
        res.push(val);
    }
    res
}

fn deltas(a: &[i128]) -> Vec<i128> {
    let mut res = vec![];
    for i in 1..a.len() {
        res.push(a[i] - a[i - 1]);
    }
    res
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let mut a = input.vec::<i128>(n);
        a.sort();
        let b = input.vec::<i128>(n - 2);
        let mut coefs = vec![(1, 0, 0), (0, 1, 0)];
        for i in 2..n {
            let next = -coefs[i - 2].0 + 2 * coefs[i - 1].0;
            let next2 = -coefs[i - 2].1 + 2 * coefs[i - 1].1;
            let next3 = -coefs[i - 2].2 + 2 * coefs[i - 1].2 + b[i - 2];
            coefs.push((next, next2, next3));
        }
        let mut real_sum = 0;
        let mut sum = [0; 3];
        for i in 0..n {
            real_sum += a[i];
            sum[0] += coefs[i].0;
            sum[1] += coefs[i].1;
            sum[2] += coefs[i].2;
        }

        let mut res = vec![];
        let mut seen_first = HashSet::new();
        for &first in a.iter() {
            if !seen_first.insert(first) {
                continue;
            }
            let bmul = real_sum - sum[2] - first * sum[0];
            if bmul % sum[1] != 0 {
                continue;
            }
            let second = bmul / sum[1];
            if a.binary_search(&second).is_ok() {
                let all = generate(first, second, &coefs);
                let mut all_sorted = all.clone();
                all_sorted.sort();
                if all_sorted == a && deltas(&deltas(&all)) == b {
                    res = all;
                    break;
                }
            }
        }
        // dbg!(n, res);
        if res.is_empty() {
            out.println(-1);
        } else {
            out.println(res);
        }
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "d2_";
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
