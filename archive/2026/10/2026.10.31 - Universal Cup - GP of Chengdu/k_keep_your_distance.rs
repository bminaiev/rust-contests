#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let a = input.vec::<i64>(n);
        let l = input.vec::<i64>(n - 1);
        let res = binary_search_first_true(-1..1e16 as i64, |at_most| {
            let mut curs = vec![a[0] - at_most, a[0] + at_most];
            for i in 1..n {
                let mut nexts = vec![a[i] - at_most, a[i] + at_most];
                for &prev in curs.iter() {
                    for offset in [-l[i - 1], l[i - 1]] {
                        let next = prev + offset;
                        nexts.push(next);
                    }
                }
                let mut next2 = vec![];
                for &next in nexts.iter() {
                    if next > a[i] + at_most || next < a[i] - at_most {
                        continue;
                    }
                    let mut ok = false;
                    for &prev in curs.iter() {
                        if (prev - next).abs() >= l[i - 1] {
                            ok = true;
                        }
                    }
                    if ok {
                        next2.push(next);
                    }
                }
                next2.sort();
                next2.dedup();
                curs.clear();
                if next2.is_empty() {
                    return false;
                }
                curs.push(next2[0]);
                curs.push(next2[next2.len() - 1]);
            }
            true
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
    const PROBLEM_NAME: &str = "k_keep_your_distance";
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
