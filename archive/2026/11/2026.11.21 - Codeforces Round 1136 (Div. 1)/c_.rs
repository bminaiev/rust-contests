use std::time::Instant;

use algo_lib::collections::array_2d::Array2D;
use algo_lib::collections::bit_set::BitSet;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::math::gcd::gcd;
use algo_lib::math::primes::{factorize, gen_largest_prime_table};

fn solve_stupid(maxn: usize) -> Array2D<bool> {
    let mut res = Array2D::new(false, maxn, maxn);
    res[0][0] = true;
    for n in 1..maxn {
        for m in 1..maxn {
            for prev_m in 0..m {
                if gcd(prev_m as i32, m as i32) == 1 || prev_m == 0 {
                    res[n][m] ^= res[n - 1][prev_m];
                }
            }
        }
    }
    res
}

fn solve_smart(n: usize) -> Vec<BitSet> {
    let mut res = vec![];
    let mut start = BitSet::new(n);
    start.set(0, true);
    res.push(start.clone());
    let mut my_gcds = vec![vec![]; n];
    let largest_primes = gen_largest_prime_table(n + 1);
    for g in 2..n {
        let mut ok = true;
        for f in factorize(&largest_primes, g) {
            if f.power > 1 {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        for m in (g * 2..n).step_by(g) {
            my_gcds[m].push(g);
        }
    }
    let mut for_gcd = vec![BitSet::new(n); n];
    let mut pref = start.clone();
    for val in 1..n {
        let mut cur = pref.clone();
        for &g in my_gcds[val].iter() {
            // dbg!(val, g, &for_gcd[g]);
            cur ^= &for_gcd[g];
        }
        cur = cur.shift_higher(1);
        for &g in my_gcds[val].iter() {
            for_gcd[g] ^= &cur;
        }
        for_gcd[val] ^= &cur;
        pref ^= &cur;
        // dbg!(val, cur);
        res.push(cur);
    }
    let mut cur_pref = BitSet::new(n);
    for val in 1..n {
        cur_pref ^= &res[val];
        res[val] = cur_pref.clone();
    }
    res
}

fn solve(input: &mut Input, out: &mut Output) {
    const MAXN: usize = 50_010;
    let tc = input.usize();
    let res = solve_smart(MAXN);
    for _ in 0..tc {
        let n = input.usize();
        let m = input.usize();
        out.println(if res[m].get(n) { 1 } else { 0 })
    }
}

fn stress() {
    const N: usize = 50_000;
    // let res = solve_stupid(N);
    let start = Instant::now();
    let res2 = solve_smart(N);
    dbg!(start.elapsed());
    // for m in 1..N {
    //     dbg!(m);
    //     for n in 1..N {
    //         let slow = res[n][m];
    //         let fast = res2[m].get(n);
    //         if slow != fast {
    //             dbg!(n, m, slow, fast);
    //         }
    //     }
    // }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "c_";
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
