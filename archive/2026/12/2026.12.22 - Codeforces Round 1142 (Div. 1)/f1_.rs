#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

#[derive(Clone, Copy)]
struct Segm {
    l: i64,
    r: i64,
    id: usize,
}

fn intersection(a: &[Segm]) -> Option<i64> {
    let mut mx_l = i64::MIN;
    let mut mn_r = i64::MAX;
    for s in a.iter() {
        mx_l = mx_l.max(s.l);
        mn_r = mn_r.min(s.r);
    }
    if mx_l <= mn_r {
        Some(mx_l)
    } else {
        None
    }
}

fn solve_case(a: &[Segm]) -> Option<Vec<i64>> {
    let mut big = vec![];
    let mut small = vec![];
    for i in 0..a.len() {
        let mut is_big = false;
        for j in 0..a.len() {
            if i == j {
                continue;
            }
            if a[i].l <= a[j].l && a[j].r <= a[i].r {
                if a[i].l == a[j].l && a[i].r == a[j].r && j < i {
                    continue;
                }
                is_big = true;
            }
        }
        if is_big {
            big.push(a[i]);
        } else {
            small.push(a[i]);
        }
    }
    small.sort_by_key(|s| s.l);
    for i in 0..(small.len() - 1) {
        if small[i].r > small[i + 1].r {
            unreachable!();
        }
    }
    big.sort_by_key(|s| s.r);
    assert!(small.len() >= 1);
    let mut dp = vec![usize::MAX; small.len() + 1];
    let n = a.len();
    let mut res = vec![vec![i64::MAX; n]; small.len() + 1];
    dp[0] = 0;
    for ok_pref in 0..dp.len() - 1 {
        let used_cnt = dp[ok_pref];
        if used_cnt == usize::MAX {
            continue;
        }
        {
            // only take ok_pref
            let mut cur_res = res[ok_pref].clone();
            for i in used_cnt..big.len() {
                let tmp = [small[ok_pref], big[i]];
                if let Some(x) = intersection(&tmp) {
                    cur_res[small[ok_pref].id] = x;
                    cur_res[big[i].id] = x;
                    if dp[ok_pref + 1] > i + 1 {
                        dp[ok_pref + 1] = i + 1;
                        res[ok_pref + 1] = cur_res.clone();
                    }
                    break;
                }
            }
        }
        let mut segs = vec![small[ok_pref]];
        for i in ok_pref + 1..small.len() {
            segs.push(small[i]);
            if let Some(x) = intersection(&segs) {
                let mut cur_res = res[ok_pref].clone();
                for j in ok_pref..=i {
                    cur_res[small[j].id] = x;
                }
                if dp[i + 1] > used_cnt {
                    dp[i + 1] = used_cnt;
                    res[i + 1] = cur_res.clone();
                }
            } else {
                break;
            }
        }
    }
    if dp[small.len()] == usize::MAX {
        None
    } else {
        let mut res = res[small.len()].clone();
        for i in 0..n {
            if res[i] == i64::MAX {
                let mut ok = false;
                for j in 0..n {
                    if res[j] != i64::MAX && res[j] >= a[i].l && res[j] <= a[i].r {
                        res[i] = res[j];
                        ok = true;
                        break;
                    }
                }
                assert!(ok);
            }
        }
        {
            let mut res_tmp = res.clone();
            for i in 0..n {
                assert!(res[i] >= a[i].l && res[i] <= a[i].r);
            }
            res_tmp.sort();
            let mut i = 0;
            while i != n {
                let mut j = i;
                while j != n && res_tmp[j] == res_tmp[i] {
                    j += 1;
                }
                assert!(j - i > 1);
                i = j;
            }
        }
        Some(res)
    }
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let mut a = vec![];
        for i in 0..n {
            let l = input.i64();
            let r = input.i64();
            a.push(Segm { l, r, id: i });
        }
        if let Some(res) = solve_case(&a) {
            out.println("YES");
            out.println(res);
        } else {
            out.println("NO");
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
    const PROBLEM_NAME: &str = "f1_";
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
