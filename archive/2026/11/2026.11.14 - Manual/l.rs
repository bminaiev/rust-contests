use std::collections::HashSet;

use algo_lib::collections::array_2d::Array2D;
use algo_lib::collections::permutation::Permutation;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rand::Random;

fn solve(input: &mut Input, out: &mut Output) {}

fn stress() {
    let n = 4;
    for it in 1.. {
        dbg!(it);
        let mut checked = Array2D::new(false, n, n);
        let mut rnd = Random::new(it);
        let mut queries = vec![];
        for _ in 0..n - 1 {
            let mut cur = vec![];
            let mut last = rnd.gen_range(0..n);
            cur.push(last);
            let mut seen = vec![false; n];
            seen[last] = true;
            for _ in 0..n - 1 {
                let mut cands = vec![];
                for v in 0..n {
                    if !seen[v] && !checked[last][v] {
                        cands.push(v);
                    }
                }
                if cands.is_empty() {
                    for v in 0..n {
                        if !seen[v] {
                            cands.push(v);
                        }
                    }
                }
                let cid = rnd.gen_range(0..cands.len());
                let next = cands[cid];
                cur.push(next);
                seen[next] = true;
                last = next;
            }
            assert_eq!(cur.len(), n);
            for i in 0..n - 1 {
                checked[cur[i]][cur[i + 1]] = true;
            }
            queries.push(cur);
        }
        let mut p = Permutation::new(n);
        let mut seen = HashSet::new();
        let mut found = true;
        loop {
            let mut real_next = vec![n; n];
            for i in 0..n - 1 {
                let pi = p[i];
                let pj = p[i + 1];
                real_next[pi] = pj;
            }
            let mut answers = Array2D::new(false, n - 1, n - 1);
            for i in 0..n - 1 {
                for j in 0..n - 1 {
                    let cur = queries[i][j];
                    let next = queries[i][j + 1];
                    if real_next[cur] == next {
                        answers[i][j] = true;
                    }
                }
            }
            if !seen.insert(answers) {
                found = false;
                break;
            }
            if !p.next() {
                break;
            }
        }
        if found {
            dbg!(queries);
            break;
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
    const PROBLEM_NAME: &str = "l";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    // run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "1");
    run_stress(stress);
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
