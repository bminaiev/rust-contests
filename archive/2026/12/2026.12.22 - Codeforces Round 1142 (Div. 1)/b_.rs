#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve_case(k: usize, xs: &[i64], hs: &[i64]) -> i64 {
    let mut levels = vec![];
    let n = xs.len();
    for i in 0..n {
        levels.push(hs[i] + xs[i]);
    }
    let need_diff = levels[n - 1] - levels[0];
    if need_diff <= 0 {
        return 0;
    }
    if need_diff > n as i64 {
        return -1;
    }
    if need_diff == 1 {
        return 1;
    }
    let mut dp = vec![i64::MAX / 2; need_diff as usize + 2];
    // dp[0] = 0;
    dp[1] = 0;
    for i in 1..n - 1 {
        let cur_diff = levels[i] - levels[0] + 1;
        if cur_diff <= 0 || cur_diff > need_diff {
            continue;
        }
        let pos = cur_diff as usize;
        dp[pos] = dp[pos].min(dp[pos - 1]);
        dp[pos - 1] += 1;
    }
    for diff in 1..need_diff as usize {
        if dp[diff] <= k as i64 {
            return -1;
        }
    }
    need_diff
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let k = input.usize();
        let mut xs = vec![];
        let mut hs = vec![];
        for _ in 0..n {
            xs.push(input.i64());
            hs.push(input.i64());
        }
        out.println(solve_case(k, &xs, &hs));
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "b_";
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
