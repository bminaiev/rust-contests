#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let s = input.string();
        let mut l = 0;
        let mut r = s.len();
        let mut rev = false;
        let mut res = vec![];
        let vowels = [b'A', b'E', b'I', b'O', b'U'];
        let is_vowel = |pos: usize| vowels.contains(&s[pos]);
        while r - l > 0 {
            if rev {
                if !is_vowel(l) {
                    res.push(s[l]);
                    l += 1;
                } else if is_vowel(r - 1) {
                    res.push(s[r - 1]);
                    r -= 1;
                    rev = false;
                } else {
                    break;
                }
            } else {
                if !is_vowel(r - 1) {
                    res.push(s[r - 1]);
                    r -= 1;
                } else if is_vowel(l) {
                    res.push(s[l]);
                    l += 1;
                    rev = true;
                } else {
                    break;
                }
            }
        }
        if res.len() == s.len() {
            res.reverse();
            out.println(String::from_utf8(res).unwrap());
        } else {
            out.println(-1);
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
    const PROBLEM_NAME: &str = "e";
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
