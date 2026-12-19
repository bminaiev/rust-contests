#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let k = input.usize() / 2;
        let mut s = input.string();
        let mut ones = vec![];
        let mut zeros = vec![];
        let mut to_change = vec![];
        for pos in 0..n {
            if s[pos] == b'0' {
                zeros.push(pos);
            } else {
                ones.push(pos);
            }
        }
        for i in 0..k.min(ones.len()) {
            to_change.push(ones[i]);
        }
        zeros.reverse();
        for i in 0..k.min(zeros.len()) {
            to_change.push(zeros[i]);
        }
        to_change.sort();
        let mut values = vec![];
        for &pos in to_change.iter() {
            values.push(s[pos]);
        }
        values.sort();
        for i in 0..values.len() {
            s[to_change[i]] = values[i];
        }
        out.println(std::str::from_utf8(&s).unwrap());
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "i_in_a_single_sort";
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
