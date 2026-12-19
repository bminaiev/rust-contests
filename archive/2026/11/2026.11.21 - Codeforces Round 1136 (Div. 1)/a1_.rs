use std::collections::BTreeSet;

#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let c1 = input.usize();
        let c2 = input.usize();
        let _ = input.usize();
        let s = input.string();
        let mut res = (c1 + c2, 1000);
        let mut can = BTreeSet::new();
        can.insert((c1, c2));
        let mut pr = 0;
        for &c in s.iter() {
            pr += 1;
            let mut ncan = BTreeSet::new();
            for &(c1, c2) in can.iter() {
                if c == b'-' {
                    if c1 > 0 {
                        ncan.insert((c1 - 1, c2));
                    }
                    if c2 > 0 {
                        ncan.insert((c1 + 1, c2 - 1));
                    }
                } else {
                    if c1 > 0 {
                        ncan.insert((c1 - 1, c2 + 1));
                    }
                    if c2 > 0 {
                        ncan.insert((c1, c2 + 1));
                    }
                }
            }
            can = ncan;
            for &(c1, c2) in can.iter() {
                res = res.max((c1 + c2, 1000 - pr));
            }
        }
        dbg!(1000 - res.1);
        out.println(res.0);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "a1_";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    // run_tests(PROBLEM_NAME, run);
    run_single_test(PROBLEM_NAME, run, "2");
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
