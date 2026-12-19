#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rand::Random;

#[derive(Clone)]
struct State {
    vals: Vec<[i64; 4]>,
    history: Vec<[usize; 3]>,
    n: usize,
}

impl State {
    fn new(n: usize) -> Self {
        let mut vals = vec![[0; 4]; n];
        for v in 0..n {
            vals[v][0] = v as i64;
            vals[v][1] = 1;
        }
        Self {
            vals,
            history: vec![],
            n,
        }
    }

    fn sub(&self, i: usize, j: usize, k: usize) -> Option<Self> {
        let mut res = self.clone();
        for v in 2..self.n {
            res.vals[v][i] = (res.vals[v][j] - res.vals[v][k]).max(0);
        }
        res.history.push([i, j, k]);
        res.valid()
    }

    fn sq(&self, i: usize, j: usize) -> Option<Self> {
        let mut res = self.clone();
        for v in 2..self.n {
            res.vals[v][i] = res.vals[v][j] * res.vals[v][j];
        }
        res.history.push([i, j, usize::MAX]);
        res.valid()
    }

    fn valid(self) -> Option<Self> {
        for v in 2..self.n {
            for i in 0..4 {
                if self.vals[v][i] > (v * v * v * v) as i64 {
                    return None;
                }
            }
        }
        Some(self)
    }

    fn cnt_cubes(&self) -> (usize, usize) {
        let mut good = 0;
        let mut bad = 0;
        for v in 2..self.n {
            let mut ok = false;
            for i in 0..4 {
                if self.vals[v][i] == (v * v * v) as i64 {
                    ok = true;
                }
            }
            if ok {
                good += 1;
            } else {
                bad += 1;
            }
        }
        (good, bad)
    }
}

fn stress() {
    for it in 43748.. {
        // dbg!(it);
        let mut rnd = Random::new(it);
        let mut states = vec![];
        states.push(State::new(8));
        let rounds = rnd.gen_range(1..55);
        let ops = rnd.gen_range(1..20);
        let mut best = (0, 0);
        let bsz = rnd.gen_range(1..50);
        for _ in 0..rounds {
            let mut nstates = vec![];
            for st in states.iter() {
                for _ in 0..ops {
                    let nst = if rnd.gen_bool() {
                        st.sq(rnd.gen_range(0..4), rnd.gen_range(0..4))
                    } else {
                        st.sub(
                            rnd.gen_range(0..4),
                            rnd.gen_range(0..4),
                            rnd.gen_range(0..4),
                        )
                    };
                    if let Some(nst) = nst {
                        nstates.push(nst);
                    }
                }
            }
            states = nstates;
            for s in states.iter() {
                best = best.max(s.cnt_cubes());
                if s.cnt_cubes().1 == 0 {
                    dbg!("WOW");
                    let mut nhistory = s.history.clone();
                    for _ in 0..10000 {
                        // unreachable!();
                        let fr = rnd.gen_double();
                        let mut nhi = vec![];
                        for h in nhistory.iter() {
                            if rnd.gen_double() < fr {
                                nhi.push(h.clone());
                            }
                        }
                        let mut s2 = Some(State::new(11));
                        for h in nhi.iter() {
                            if let Some(s22) = s2 {
                                if h[2] == usize::MAX {
                                    s2 = s22.sq(h[0], h[1]);
                                } else {
                                    s2 = s22.sub(h[0], h[1], h[2]);
                                }
                            }
                        }
                        if let Some(s2) = s2 {
                            if s2.cnt_cubes().0 == s.cnt_cubes().0 && nhi.len() < nhistory.len() {
                                nhistory = nhi;
                                dbg!(s2.cnt_cubes());
                            }
                        }
                    }

                    for h in nhistory.iter() {
                        dbg!(h);
                    }
                    // unreachable!();
                    // for v in 2..s.n {
                    //     dbg!(v, s.vals[v]);
                    // }
                    break;
                }
            }
            // rnd.shuffle(&mut states);
            states.sort_by_key(|s| s.cnt_cubes());
            states.reverse();
            states.truncate(bsz);
        }
        // dbg!(best);
        // if best.1 == 0 {
        //     assert!(false);
        // }
    }
}

fn solve(input: &mut Input, out: &mut Output) {}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "c_blindfolded_cubing";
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
