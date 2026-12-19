use std::collections::HashMap;

use algo_lib::collections::fx_hash_map::FxHashMap;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rand::Random;

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let m = input.usize();
    let q = input.usize();
    let mut s = input.string();
    let mut g = vec![vec![]; n];
    for _ in 0..m {
        let fr = input.usize() - 1;
        let to = input.usize() - 1;
        g[fr].push(to);
        g[to].push(fr);
    }
    let mut rnd = Random::new(12312321);
    let mut colors = vec![0; n];
    const M: usize = 200;
    for v in 0..n {
        if g[v].len() <= 1 {
            continue;
        }
        let sz = g[v].len();
        for _ in 0..M * sz {
            let x = g[v][rnd.gen_range(0..sz)];
            let y = g[v][rnd.gen_range(0..sz)];
            if x != y {
                let c = rnd.gen_u64();
                colors[x] ^= c;
                colors[y] ^= c;
                colors[v] ^= c;
            }
        }
    }
    let mut always_even = true;
    for v in 0..n {
        if g[v].len() <= 1 {
            continue;
        }
        let sz = g[v].len();
        for _ in 0..M * sz / 2 {
            let x = g[v][rnd.gen_range(0..sz)];
            let y = g[v][rnd.gen_range(0..sz)];
            if x != y {
                let mut cc = [colors[v], colors[x], colors[y]];
                cc.sort();
                if (cc[0] == cc[2]) || (cc[0] != cc[1] && cc[1] != cc[2]) {
                    always_even = false;
                }
            }
        }
        if !always_even {
            break;
        }
    }
    let mut hm = FxHashMap::default();
    for &color in colors.iter() {
        hm.insert(color, [0, 0]);
    }
    for v in 0..n {
        let c = colors[v];
        let st = (s[v] - b'0') as usize;
        hm.entry(c).or_default()[st] += 1;
    }
    let mut cnt_bad = 0;
    let mut cnt_ones = 0;
    for (k, v) in hm.iter() {
        if v[0] != 0 && v[1] != 0 {
            cnt_bad += 1;
        }
        if v[0] == 0 {
            cnt_ones += 1;
        }
    }
    for _ in 0..q {
        let v = input.usize() - 1;
        let st = (s[v] - b'0') as usize;
        let entry = hm.get_mut(&colors[v]).unwrap();
        if entry[0] != 0 && entry[1] != 0 {
            cnt_bad -= 1;
        }
        if entry[0] == 0 {
            cnt_ones -= 1;
        }
        entry[st] -= 1;
        s[v] = b'1' ^ b'0' ^ s[v];
        let st = (s[v] - b'0') as usize;
        entry[st] += 1;
        if entry[0] != 0 && entry[1] != 0 {
            cnt_bad += 1;
        }
        if entry[0] == 0 {
            cnt_ones += 1;
        }
        let bad_parity = always_even && (cnt_ones % 2 == 1);
        if cnt_bad == 0 && !bad_parity {
            out.println("Yes");
        } else {
            out.println("No");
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
    const PROBLEM_NAME: &str = "b_three_vertices";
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
