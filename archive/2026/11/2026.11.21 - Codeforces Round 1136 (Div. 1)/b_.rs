#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;
use algo_lib::misc::pref_sum::PrefSum;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let a = input.vec::<i64>(n);
        let pref_sum = a.pref_sum();
        let res = binary_search_first_true(0..1e16 as i64, |max_dist| {
            if a[0] >= max_dist || a[n - 1] >= max_dist {
                return false;
            }
            let mut left_bad_len = 0;
            while left_bad_len <= n && pref_sum[left_bad_len] <= max_dist {
                left_bad_len += 1;
            }
            if left_bad_len > n {
                return true;
            }
            let mut right_bad_len = 0;
            while right_bad_len <= n && pref_sum[n] - pref_sum[n - right_bad_len] <= max_dist {
                right_bad_len += 1;
            }
            let left_len = left_bad_len - 1;
            let right_len = right_bad_len - 1;
            if left_len + right_len <= n {
                return false;
            }
            let mut sum = pref_sum[n];
            for i in (n - right_len)..left_len {
                sum -= a[i];
            }
            sum <= max_dist
        });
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
    const PROBLEM_NAME: &str = "b_";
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
