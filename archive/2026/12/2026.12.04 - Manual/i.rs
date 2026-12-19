use algo_lib::collections::array_2d::Array2D;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rand::Random;

fn solve_slow(s: &[Vec<u8>]) -> u16 {
    let n = s.len();
    let m = s[0].len();
    let mut res = 0u16;
    for x in 0..n {
        for y in 0..m {
            for len in 1..=n.max(m) {
                if x + len > n || y + len > m {
                    break;
                }
                let mut ok = true;
                let mut bads = vec![];
                for x1 in x..x + len {
                    for y1 in y..y + len {
                        if s[x1][y1] == b'X' {
                            ok = false;
                        } else if s[x1][y1] == b'.' {
                            bads.push((x1, y1));
                        }
                    }
                }
                bads.sort();
                for w in bads.windows(2) {
                    if w[0].1 > w[1].1 {
                        ok = false;
                    }
                }
                if ok {
                    res = res.max(len as u16);
                }
            }
        }
    }
    res
}

fn solve_case(s: &[Vec<u8>]) -> u16 {
    let n = s.len();
    let m = s[0].len();
    let mut wall_dist = Array2D::new(0u16, n + 1, m + 1);
    let mut first_right = Array2D::new(0u16, n + 1, m + 1);
    let mut first_down = Array2D::new(0u16, n + 1, m + 1);
    let mut first_diag = Array2D::new((0u16, 0u16), n + 1, m + 1);
    let mut ans = Array2D::new(0u16, n + 1, m + 1);
    let mut final_ans = 0u16;
    for x in (0..n).rev() {
        for y in (0..m).rev() {
            {
                // wall dist
                if s[x][y] == b'X' {
                    wall_dist[x][y] = 0;
                } else {
                    let r = wall_dist[x][y + 1]
                        .min(wall_dist[x + 1][y])
                        .min(wall_dist[x + 1][y + 1]);
                    wall_dist[x][y] = r + 1;
                }
            }
            {
                if s[x][y] == b'.' {
                    first_right[x][y] = 0;
                    first_down[x][y] = 0;
                    first_diag[x][y] = (0, 0);
                } else {
                    first_right[x][y] = first_right[x][y + 1] + 1;
                    first_down[x][y] = first_down[x + 1][y] + 1;
                    first_diag[x][y] = (
                        first_diag[x + 1][y + 1].0 + 1,
                        first_diag[x + 1][y + 1].1 + 1,
                    );
                    let mut diag_dist = first_diag[x][y].0.max(first_diag[x][y].1);
                    // dbg!("???");
                    // dbg!(
                    //     x,
                    //     y,
                    //     diag_dist,
                    //     first_right[x][y],
                    //     first_down[x][y],
                    //     first_diag[x][y]
                    // );
                    if first_right[x][y] <= diag_dist {
                        diag_dist = first_right[x][y];
                        first_diag[x][y] = (0, first_right[x][y]);
                    }
                    if first_down[x][y] <= diag_dist {
                        first_diag[x][y] = (first_down[x][y], 0);
                    }
                }
            }
            {
                ans[x][y] = ans[x + 1][y + 1] + 1;
                //
                {
                    let nx = x + 1 + first_diag[x + 1][y + 1].0 as usize;
                    let ny = y + 1 + first_diag[x + 1][y + 1].1 as usize;
                    // dbg!(x, y, nx, ny);
                    let bad_x = if nx < n {
                        nx + 1 + first_down[nx + 1][y] as usize
                    } else {
                        n
                    };
                    let bad_y = if ny < m {
                        ny + 1 + first_right[x][ny + 1] as usize
                    } else {
                        m
                    };
                    let bad_diag = (nx - x).max(ny - y) as u16;
                    let bad_same_raw = (bad_x - x).min(bad_y - y) as u16;
                    // dbg!(x, y, nx, ny, bad_x, bad_y, bad_diag, bad_same_raw);

                    ans[x][y] = ans[x][y].min(bad_diag.max(bad_same_raw));
                }
                // dbg!(x, y, ans[x][y]);
                {
                    let right = first_right[x][y + 1] + 1;
                    let down = first_down[x + 1][y] + 1;
                    let mx = right.max(down);
                    ans[x][y] = ans[x][y].min(mx);
                }
                //
                ans[x][y] = ans[x][y].min(wall_dist[x][y]);
            }
            // dbg!(x, y, ans[x][y], first_diag[x][y]);
            final_ans = final_ans.max(ans[x][y]);
        }
    }
    // dbg!(wall_dist);
    // dbg!(first_right);
    // dbg!(first_down);
    // dbg!(first_diag);
    // dbg!(ans);
    final_ans
}

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let _m = input.usize();
    let mut ss = Vec::with_capacity(n);
    for _ in 0..n {
        let s = input.string();
        ss.push(s);
    }
    let res = solve_case(&ss);
    out.println(res);
}

fn stress() {
    for it in 388272.. {
        dbg!(it);
        let mut rnd = Random::new(it);
        const N: usize = 30;
        let n = rnd.gen_range(1..N);
        let m = rnd.gen_range(1..N);
        let mut s = vec![vec![b'.'; m]; n];
        for x in 0..n {
            for y in 0..m {
                let rr = rnd.gen_range(0..3);
                if rr == 0 {
                    s[x][y] = b'X';
                } else if rr == 1 {
                    s[x][y] = b'.';
                } else {
                    s[x][y] = b'#';
                }
            }
        }
        let slow = solve_slow(&s);
        let fast = solve_case(&s);
        if slow != fast {
            for ss in s.iter() {
                dbg!(String::from_utf8(ss.clone()).unwrap());
            }
            dbg!(slow, fast);
            assert_eq!(slow, fast);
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
    const PROBLEM_NAME: &str = "i";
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
