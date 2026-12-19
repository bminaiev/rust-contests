#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::math::modulo::Mod_998_244_353;
use algo_lib::misc::rand::Random;
use algo_lib::misc::vec_apply_delta::ApplyDelta;
use algo_lib::seg_trees::fenwick::Fenwick;

type Mod = Mod_998_244_353;

fn solve_fast(mut v: &[usize]) -> Mod {
    let n = v.len();
    let mut pw2 = vec![Mod::ZERO; n + 1];
    pw2[0] = Mod::ONE;
    for i in 1..=n {
        pw2[i] = pw2[i - 1] + pw2[i - 1];
    }
    let mut fenw = Fenwick::<i32>::new(n);
    for i in 0..n {
        fenw.add(i, 1);
    }
    let mut res = Mod::ZERO;
    let mut rev = false;
    loop {
        let n = v.len();
        if n == 0 {
            break;
        }

        let mut cnt_more = 0;

        let first = if rev { v[n - 1] } else { v[0] };
        let last = v[0] + v[n - 1] - first;

        if first > last {
            res += Mod::ONE;
            rev = !rev;
            // dbg!("here!");
            let rest = if rev { &v[1..] } else { &v[..n - 1] };
            let last = first;
            // for &x in rest.iter() {
            //     assert_ne!(x, last);
            //     if x > last {
            //         cnt_more += 1;
            //     }
            // }
            fenw.add(last, -1);
            let cnt_more = fenw.get_suffix_sum(last) as usize;
            // assert_eq!(cnt_more, cnt_more2);
            // dbg!(last, rest, cnt_more);
            if cnt_more > 0 {
                res += pw2[cnt_more - 1];
            }
            v = rest;
        } else {
            let rest = if rev { &v[1..] } else { &v[..n - 1] };
            // for &x in rest.iter() {
            //     assert_ne!(x, last);
            //     if x > last {
            //         cnt_more += 1;
            //     }
            // }
            fenw.add(last, -1);
            let cnt_more = fenw.get_suffix_sum(last) as usize;
            // dbg!(last, rest, cnt_more);
            if cnt_more > 0 {
                res += pw2[cnt_more - 1];
            }
            v = rest;
        }
        // v = rest;
    }
    res
}

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let v = input.vec::<usize>(n).sub_from_all(1);
    let res = solve_fast(&v);
    out.println(res);
}

fn go(a: &mut [usize]) -> Mod {
    let n = a.len();
    if n == 0 {
        return Mod::ZERO;
    }
    let mut res = Mod::ZERO;
    if a[0] > a[n - 1] {
        a.reverse();
        res += Mod::ONE;
    }
    res += go(&mut a[..n - 1]);
    res += go(&mut a[1..]);
    res
}

fn stress() {
    for it in 17.. {
        dbg!(it);
        let mut rnd = Random::new(it);
        let n = rnd.gen_range(1..10);
        let p = rnd.gen_permutation(n);
        dbg!(p);
        let fast = solve_fast(&p);
        dbg!(fast);
        let slow = go(&mut p.to_vec());
        dbg!(slow);
        assert_eq!(slow, fast);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "a_reverse_recurse";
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
