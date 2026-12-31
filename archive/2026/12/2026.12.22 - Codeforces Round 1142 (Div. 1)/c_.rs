#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rec_function::{Callable2, Callable3, RecursiveFunction2, RecursiveFunction3};

fn solve_case(g: &[Vec<usize>], c: &[i32], try_leaf: bool) -> Option<Vec<i32>> {
    let n = g.len();
    let mut root = 0;
    for i in 1..n {
        if c[root] < c[i] {
            root = i;
        }
    }
    let mut real_root = root;
    for v in 0..n {
        if c[v] != c[root] {
            continue;
        }
        if try_leaf && g[v].len() == 1 {
            real_root = v;
            break;
        }
        if !try_leaf && g[v].len() > 1 {
            real_root = v;
            break;
        }
    }
    root = real_root;
    let mut res = vec![0; n];
    let mut res_it = 1;
    let mut ok = true;
    // rec(v, p, is_high?)
    RecursiveFunction3::new(|f, v: usize, p: usize, is_high: bool| {
        if !is_high {
            res[v] = res_it;
            res_it += 1;
        }
        let mut is_leaf = true;
        for &to in g[v].iter() {
            if to == p {
                continue;
            }
            is_leaf = false;
            if c[to] != c[v] && c[to] != c[v] - 1 {
                ok = false;
            }
            let child_is_high = c[to] == c[v] - 1;
            f.call(to, v, child_is_high);
        }
        if is_leaf && !is_high {
            ok = false;
        }

        if is_high {
            res[v] = res_it;
            res_it += 1;
        }
    })
    .call(root, root, true);
    let mut cnt_ok = 0;
    // rec(v, p) -> max_child
    RecursiveFunction2::new(|f, v: usize, p: usize| -> i32 {
        let mut max = 0;
        let mut ok = true;
        for &to in g[v].iter() {
            if to == p {
                continue;
            }
            let mx_child = f.call(to, v);
            max = max.max(mx_child);
            if mx_child > res[v] {
                ok = false;
            }
        }
        if ok {
            cnt_ok += 1;
        }
        max = max.max(res[v]);
        max
    })
    .call(root, root);
    if cnt_ok != c[root] {
        ok = false;
    }
    if ok {
        Some(res)
    } else {
        None
    }
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let c = input.vec::<i32>(n);
        let mut g = vec![vec![]; n];
        for _ in 0..n - 1 {
            let u = input.usize() - 1;
            let v = input.usize() - 1;
            g[u].push(v);
            g[v].push(u);
        }
        if let Some(res) = solve_case(&g, &c, true) {
            out.println(res);
        } else {
            if let Some(res) = solve_case(&g, &c, false) {
                out.println(res);
            } else {
                out.println(-1);
            }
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
    const PROBLEM_NAME: &str = "c_";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "2");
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
