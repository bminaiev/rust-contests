#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::vec_apply_delta::ApplyDelta;

struct Solver {
    n: usize,
    rows: Vec<i32>,
    cols: Vec<i32>,
    ans: usize,
    alive_rows: Vec<bool>,
}

impl Solver {
    fn new(a: &[i32]) -> Self {
        let n = a.len();
        let mut rows = vec![0; n];
        let mut cols = vec![0; n];
        for i in 0..n {
            rows[i] = a[i];
            cols[a[i] as usize] = i as i32;
        }
        let alive_rows = vec![true; n];
        Self {
            n,
            rows,
            cols,
            ans: 0,
            alive_rows,
        }
    }

    fn exist(&self, r: i32, c: i32) -> bool {
        if r < 0 || r >= self.n as i32 || c < 0 || c >= self.n as i32 {
            return false;
        }
        self.rows[r as usize] == c && self.alive_rows[r as usize]
    }

    fn is_covered(&self, r: i32, c: i32) -> bool {
        for dx in [-1, 1] {
            for dy in [-1, 1] {
                if self.exist(r + dx, c + dy) {
                    return true;
                }
            }
        }
        false
    }

    fn go(&mut self, rem_rows: &[i32]) {
        let mut rem_cols = vec![];
        for &r in rem_rows {
            rem_cols.push(self.rows[r as usize]);
        }
        for &r in rem_rows.iter() {
            for &c in rem_cols.iter() {
                if !self.is_covered(r, c) {
                    return;
                }
            }
        }
        self.ans = self.ans.max(rem_rows.len());
        for &r1 in rem_rows.iter() {
            for dr1 in [-1, 1].iter() {
                let r2 = r1 + dr1;
                if r2 < 0 || r2 >= self.n as i32 {
                    continue;
                }
                let c2 = self.rows[r2 as usize];
                for &dc in [-1, 1].iter() {
                    let c3 = c2 + dc;
                    if c3 < 0 || c3 >= self.n as i32 {
                        continue;
                    }
                    let r3 = self.cols[c3 as usize];
                    {
                        // try to add r3
                        if rem_rows.contains(&r3) {
                            continue;
                        }
                        let mut new_rem_rows = rem_rows.to_vec();
                        new_rem_rows.push(r3);
                        self.alive_rows[r3 as usize] = false;
                        self.go(&new_rem_rows);
                        self.alive_rows[r3 as usize] = true;
                    }
                }
            }
        }
    }

    fn find_ans(&mut self) -> usize {
        for r in 0..self.n as i32 {
            self.alive_rows[r as usize] = false;
            self.go(&[r]);
            self.alive_rows[r as usize] = true;
        }
        self.ans
    }
}

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let a = input.vec::<i32>(n).sub_from_all(1);
    let mut solver = Solver::new(&a);
    let ans = solver.find_ans();
    out.println(n - ans);
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "k_king_for_a_day";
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
