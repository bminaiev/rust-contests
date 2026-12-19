use std::collections::BTreeMap;

#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

fn solve_case_seen(seen: &[bool]) -> Option<usize> {
    let n = seen.len();
    let mut dp = vec![usize::MAX / 2; n + 1];
    dp[0] = 0;
    for delta in 1..n {
        if seen[delta] {
            for x in (0..=n - delta).rev() {
                let ndp = dp[x] + 1;
                if dp[x + delta] > ndp {
                    dp[x + delta] = ndp;
                }
            }
        }
    }
    if dp[n] >= usize::MAX / 2 {
        None
    } else {
        Some(dp[n])
    }
}

fn solve_case_fast(seen: &[bool]) -> Option<usize> {
    let n = seen.len();
    for v in 1..n {
        if seen[v] && seen[n - v] && v != n - v {
            return Some(2);
        }
    }
    let mut all_vals = vec![];
    for v in 1..n {
        if seen[v] {
            all_vals.push(v);
        }
    }
    for i in 0..all_vals.len() {
        let v1 = all_vals[i];
        for j in i + 1..all_vals.len() {
            let v2 = all_vals[j];
            if v1 + v2 + v2 + 1 > n {
                break;
            }
            if seen[n - v1 - v2] {
                return Some(3);
            }
        }
    }
    None
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let mut more_reqs = 3 * n / 4;
        let mut ask = |x: usize| -> bool {
            assert!(more_reqs >= 1);
            more_reqs -= 1;
            out.println(format!("? {x}"));
            out.flush();
            let s = input.string();
            assert!(s[0] == b'Y' || s[0] == b'N');
            s[0] == b'Y'
        };
        // 0 -- don't know
        // 1 -- exist
        // 2 -- doesn't exist
        let mut values = vec![0; n + 1];
        for v in 1..=n / 2 {
            if ask(v) {
                values[v] = 1;
            } else {
                values[v] = 2;
            }
        }
        let total_set_size = n / 2;
        let mut cnt_ones = 0;
        for v in 1..=n / 2 {
            if values[v] == 1 {
                cnt_ones += 1;
            }
        }
        let cnt_twos = n / 2 - cnt_ones;
        let mut found = false;
        let less_of = if cnt_ones < cnt_twos { 1 } else { 2 };
        for v in 1..=(n - 1) / 2 {
            if values[v] == less_of {
                let paired = n - v;
                if ask(paired) {
                    values[paired] = 1;
                } else {
                    values[paired] = 2;
                }
                if values[paired] == less_of {
                    out.println("! 2");
                    out.flush();
                    found = true;
                    break;
                }
            }
        }
        if found {
            continue;
        }
        if n % 2 == 0 && values[n / 2] == 2 {
            out.println("! 2");
            out.flush();
            continue;
        }
        let mut total_ones = 0;
        let mut total_twos = 0;
        for v in 1..n {
            if values[v] == 1 {
                total_ones += 1;
            } else if values[v] == 2 {
                total_twos += 1;
            }
        }
        // dbg!(total_ones, values);
        for v in 1..=(n - 1) / 2 {
            if values[v] == 1 && values[n - v] == 1 {
                out.println("! 2");
                out.flush();
                found = true;
                break;
            }
        }
        if found {
            continue;
        }
        if total_ones == total_set_size {
            for v in 1..n {
                if values[v] == 0 {
                    values[v] = 2;
                }
            }
        } else if total_twos == n - 1 - total_set_size {
            for v in 1..n {
                if values[v] == 0 {
                    values[v] = 1;
                }
            }
        } else {
            unreachable!();
        }
        let mut seen = vec![false; n];
        for v in 1..n {
            if values[v] == 1 {
                seen[v] = true;
            }
        }
        if let Some(res) = solve_case_fast(&seen) {
            out.println(format!("! {res}"));
        } else {
            out.println("! -1");
        }
        out.flush();
    }
}

fn stress_mask(have: &[bool]) {
    let n = have.len();
    let mut more_reqs = 3 * n / 4;
    let mut ask = |x: usize| -> bool {
        assert!(more_reqs >= 1);
        more_reqs -= 1;
        have[x]
    };
    // 0 -- don't know
    // 1 -- exist
    // 2 -- doesn't exist
    let mut values = vec![0; n + 1];
    for v in 1..=n / 2 {
        if ask(v) {
            values[v] = 1;
        } else {
            values[v] = 2;
        }
    }
    let total_set_size = n / 2;
    let mut cnt_ones = 0;
    for v in 1..=n / 2 {
        if values[v] == 1 {
            cnt_ones += 1;
        }
    }
    let cnt_twos = n / 2 - cnt_ones;
    let less_of = if cnt_ones < cnt_twos { 1 } else { 2 };
    for v in 1..=(n - 1) / 2 {
        if values[v] == less_of {
            let paired = n - v;
            if ask(paired) {
                values[paired] = 1;
            } else {
                values[paired] = 2;
            }
            if values[paired] == less_of {
                // TODO: !!!
                return;
            }
        }
    }
    if n % 2 == 0 && values[n / 2] == 2 {
        // TODO:!!
        return;
    }
    let mut total_ones = 0;
    let mut total_twos = 0;
    for v in 1..n {
        if values[v] == 1 {
            total_ones += 1;
        } else if values[v] == 2 {
            total_twos += 1;
        }
    }
    dbg!(values);
    for v in 1..=(n - 1) / 2 {
        if values[v] == 1 && values[n - v] == 1 {
            // TODO:!!!
            return;
        }
    }
    // dbg!(total_ones, values);
    if total_ones == total_set_size {
        for v in 1..n {
            if values[v] == 0 {
                values[v] = 2;
            }
        }
    } else if total_twos == n - 1 - total_set_size {
        for v in 1..n {
            if values[v] == 0 {
                values[v] = 1;
            }
        }
    } else {
        unreachable!();
    }
    let mut seen = vec![false; n];
    for v in 1..n {
        if values[v] == 1 {
            seen[v] = true;
        }
    }
    assert_eq!(have, seen);
}

fn stress() {
    for n in 4..25 {
        dbg!(n);
        let mut seen = BTreeMap::<usize, usize>::new();
        for mask in 0usize..1 << n {
            if (mask & 1) == 1 {
                continue;
            }
            if mask.count_ones() as usize == n / 2 {
                let mut dp = vec![usize::MAX / 2; n + 1];
                dp[0] = 0;
                for delta in 1..n {
                    if ((1 << delta) & mask) != 0 {
                        for x in (0..=n - delta).rev() {
                            let ndp = dp[x] + 1;
                            if dp[x + delta] > ndp {
                                dp[x + delta] = ndp;
                            }
                        }
                    }
                }
                // dbg!(dp[n]);
                // *seen.entry(dp[n]).or_default() += 1;
                let mut have = vec![false; n];
                for x in 1..n {
                    if ((1 << x) & mask) != 0 {
                        have[x] = true;
                    }
                }
                dbg!(have, n);
                let res1 = solve_case_seen(&have);
                let res2 = solve_case_fast(&have);
                assert_eq!(res1, res2);
                // dbg!(n, mask, have);
                // stress_mask(&have);
            }
        }
        dbg!(seen);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "a_strange_subset_sum";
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
