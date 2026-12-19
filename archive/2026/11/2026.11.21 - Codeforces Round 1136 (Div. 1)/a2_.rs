#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    let s = "+--".as_bytes();
    let mut s2 = vec![];
    for _ in 0..200 {
        s2.extend_from_slice(s);
    }
    let s2_str = String::from_utf8(s2).unwrap();
    for _ in 0..tc {
        let n = input.usize();
        out.println(s2_str.clone());
        out.flush();
        let k = input.usize();
        let cnt2 = (k + 2) / 3;
        assert!(cnt2 <= n);
        let sum = n + cnt2;
        out.println(sum);
        out.flush();
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "a2_";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    // run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "1");
    // run_stress(stress);
    run_locally(run);
    // run_dragon(solve, "W", 1..2);
}
//END MAIN

#[cfg(not(feature = "local"))]
fn main() {
    let input = algo_lib::io::input::Input::new_stdin();
    let mut output = algo_lib::io::output::Output::new_stdout();
    run(input, output);
}
