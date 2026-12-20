#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::math::gcd::gcd;

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let a = input.vec::<usize>(n);
    let mx = *a.iter().max().unwrap() + 1;
    let mut ups = vec![vec![]; mx];
    let mut downs = vec![vec![]; mx];
    for i in 1..mx {
        for j in (i..mx).step_by(i) {
            ups[i].push(j);
            downs[j].push(i);
        }
    }
    let mut cur_gcd = vec![0; mx];
    let mut alive = vec![false; mx];
    let mut dp_up = vec![0; mx];
    let mut res = 0;
    let mut queue = vec![];
    for &x in a.iter() {
        // dbg!("new val", x);
        for &d in downs[x].iter() {
            cur_gcd[d] = gcd(cur_gcd[d], x);
            if cur_gcd[d] == d && !alive[d] {
                alive[d] = true;
                {
                    let mut cur_max_up = 0;
                    for &u in ups[d].iter() {
                        cur_max_up = cur_max_up.max(dp_up[u]);
                    }
                    queue.push((d, cur_max_up + 1));
                }
            }
        }
        while let Some((value, dp_val)) = queue.pop() {
            // dbg!(value, dp_val);
            res = res.max(dp_val);
            if dp_val <= dp_up[value] {
                continue;
            }
            dp_up[value] = dp_val;
            for &d in downs[value].iter() {
                if d == value || !alive[d] {
                    continue;
                }
                if dp_up[d] < dp_val + 1 {
                    queue.push((d, dp_val + 1));
                }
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
    const PROBLEM_NAME: &str = "k_placing_integers";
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
