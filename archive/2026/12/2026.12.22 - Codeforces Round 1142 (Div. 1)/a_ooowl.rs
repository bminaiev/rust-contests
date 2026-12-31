#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let k = input.usize();
        let s = input.string();

        let mut seen_l = false;
        let mut cnt_o_before = 0;
        for c in s.iter() {
            if *c == b'o' {
                cnt_o_before += 1;
            }
        }
        let mut res = 0;
        for pos_w in (1..n).rev() {
            if s[pos_w] == b'o' {
                cnt_o_before -= 1;
            }
            if pos_w != n - 1 {
                let mut cur_k = k;
                let mut ok = true;
                if s[pos_w] != b'w' {
                    if cur_k == 0 {
                        ok = false;
                    } else {
                        cur_k -= 1;
                    }
                }
                if !seen_l {
                    if cur_k == 0 {
                        ok = false;
                    } else {
                        cur_k -= 1;
                    }
                }
                let total_before = pos_w;
                let max_ows = (cnt_o_before + cur_k).min(total_before);
                if max_ows > 0 && ok {
                    res = res.max(max_ows + 2);
                }
            }
            if s[pos_w] == b'l' {
                seen_l = true;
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
    const PROBLEM_NAME: &str = "a_ooowl";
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
