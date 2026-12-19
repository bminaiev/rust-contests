use std::ops::Range;

#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;
use algo_lib::misc::rand::Random;
use algo_lib::misc::rec_function::{Callable3, RecursiveFunction3};
use algo_lib::seg_trees::fenwick::Fenwick;

fn solve_case_slow(teams: &[Vec<i64>]) -> i64 {
    let mut all_x = vec![];
    for t in teams.iter() {
        for &x in t.iter() {
            all_x.push(x);
        }
    }
    all_x.sort();
    all_x.dedup();
    let mut res = i64::MAX;
    for i1 in 0..all_x.len() {
        for i2 in i1..all_x.len() {
            let x1 = all_x[i1];
            let x2 = all_x[i2];
            let mut cur_res = 0;
            for t in teams.iter() {
                let mut best = i64::MAX;
                for x in [x1, x2].iter() {
                    let mut sum = 0;
                    for &y in t.iter() {
                        sum += (y - x).abs();
                    }
                    best = best.min(sum);
                }
                cur_res += best;
            }
            res = res.min(cur_res);
        }
    }
    res
}

fn solve_case_fast123(teams: &[Vec<i64>]) -> i64 {
    let mut all_x = vec![];
    for t in teams.iter() {
        for &x in t.iter() {
            all_x.push(x);
        }
    }
    all_x.sort();
    all_x.dedup();
    let mut res = i64::MAX;

    let get_ans = |x1: i64, x2: i64| -> i64 {
        let mut cur_res = 0;
        for t in teams.iter() {
            let mut best = i64::MAX;
            for &x in [x1, x2].iter() {
                let mut sum = 0;
                for &y in t.iter() {
                    sum += (y - x).abs();
                }
                best = best.min(sum);
            }
            cur_res += best;
        }
        cur_res
    };

    // for i1 in 0..all_x.len() {
    //     let x1 = all_x[i1];

    //     let mut ff = vec![];
    //     for i2 in i1..all_x.len() {
    //         let x2 = all_x[i2];
    //         ff.push(get_ans(x1, x2));
    //     }
    //     dbg!(ff);

    //     let mut left = i1;
    //     let mut right = all_x.len();
    //     while right - left > 3 {
    //         let m1 = left + (right - left) / 3;
    //         let m2 = right - (right - left) / 3;
    //         let v1 = get_ans(x1, all_x[m1]);
    //         let v2 = get_ans(x1, all_x[m2]);
    //         if v1 < v2 {
    //             right = m2;
    //         } else {
    //             left = m1;
    //         }
    //     }
    //     for i2 in left..right {
    //         let x2 = all_x[i2];
    //         res = res.min(get_ans(x1, x2));
    //     }
    // }
    // let mut get_f1 = |x1: i64| -> i64 {
    //     let mut res = i64::MAX;
    //     for x2 in all_x.iter() {
    //         if x2 >= &x1 {
    //             res = res.min(get_ans(x1, *x2));
    //         }
    //     }
    //     res
    // };

    // let mut ff = vec![];
    // for x in all_x.iter() {
    //     ff.push(get_f1(*x));
    // }
    // dbg!(ff);
    // {
    //     let mut left = 0;
    //     let mut right = all_x.len();
    //     while right - left > 3 {
    //         let m1 = left + (right - left) / 3;
    //         let m2 = right - (right - left) / 3;
    //         let v1 = get_f1(all_x[m1]);
    //         let v2 = get_f1(all_x[m2]);
    //         if v1 < v2 {
    //             right = m2;
    //         } else {
    //             left = m1;
    //         }
    //     }
    //     for i in left..right {
    //         res = res.min(get_f1(all_x[i]));
    //     }
    // }
    // let mut teams = teams.to_vec();
    // for t in teams.iter_mut() {
    //     t.sort();
    // }
    // teams.sort_by_key(|t| t[t.len() / 2]);
    // for pref1 in 1..=teams.len() {
    //     let mut x_left = vec![];
    //     for t in teams[..pref1].iter() {
    //         x_left.extend_from_slice(t);
    //     }
    //     let mut x_right = vec![];
    //     for t in teams[pref1..].iter() {
    //         x_right.extend_from_slice(t);
    //     }
    //     let get_one_loc = |mut a: Vec<i64>| -> i64 {
    //         a.sort();
    //         if a.is_empty() {
    //             return 0;
    //         }
    //         let mid = a[a.len() / 2];
    //         let mut res = 0;
    //         for &x in a.iter() {
    //             res += (x - mid).abs();
    //         }
    //         res
    //     };
    //     res = res.min(get_one_loc(x_left) + get_one_loc(x_right));
    // }
    let mut opt = vec![0; all_x.len()];
    for i1 in 0..all_x.len() {
        let mut best_ans = i64::MAX;
        let mut best_i2 = 0;
        for i2 in i1..all_x.len() {
            let x1 = all_x[i1];
            let x2 = all_x[i2];
            let cur_ans = get_ans(x1, x2);
            if cur_ans < best_ans {
                best_i2 = i2;
                best_ans = cur_ans;
            }
        }
        opt[i1] = best_i2;
        // res = res.min(best_ans);
        if i1 > 0 {
            assert!(opt[i1] >= opt[i1 - 1]);
        }
    }
    dbg!(opt);
    let mut it2 = 0;
    for i1 in 0..all_x.len() {
        let mut cur_ans = get_ans(all_x[i1], all_x[it2]);
        while it2 + 1 < all_x.len() {
            let next_ans = get_ans(all_x[i1], all_x[it2 + 1]);
            if next_ans <= cur_ans {
                it2 += 1;
                cur_ans = next_ans;
            } else {
                break;
            }
        }
        res = res.min(cur_ans);
    }
    res
}

struct Team {
    x: Vec<i64>,
    pref: Vec<i64>,
    n: usize,
}

impl Team {
    fn new(mut x: Vec<i64>) -> Self {
        x.sort();
        let mut pref = vec![0; x.len() + 1];
        for i in 0..x.len() {
            pref[i + 1] = pref[i] + x[i];
        }
        Self {
            n: x.len(),
            x,
            pref,
        }
    }

    fn get_cost(&self, pos: i64) -> i64 {
        let mid = binary_search_first_true(0..self.x.len(), |i| self.x[i] >= pos);
        self.pref[self.n] - 2 * self.pref[mid] + (2 * mid as i64 - self.n as i64) * pos
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Event {
    idx: usize,
    team_id: usize,
}

struct Group {
    fenw: Fenwick<i64>,
    fenw_sum: Fenwick<i64>,
    all_x: Vec<i64>,
}

impl Group {
    fn new(all_x: &[i64]) -> Self {
        let n = all_x.len();
        Self {
            fenw: Fenwick::new(n),
            fenw_sum: Fenwick::new(n),
            all_x: all_x.to_vec(),
        }
    }

    fn change(&mut self, idx: usize, delta: i64) {
        let x = self.all_x[idx];
        self.fenw.add(idx, delta);
        self.fenw_sum.add(idx, delta * x);
    }

    fn get_cost(&self, idx: usize) -> i64 {
        let x = self.all_x[idx];
        let cnt_tot = self.fenw.get_sum(self.all_x.len() - 1);
        let cnt_left = self.fenw.get_sum(idx);
        let sum_tot = self.fenw_sum.get_sum(self.all_x.len() - 1);
        let sum_left = self.fenw_sum.get_sum(idx);
        sum_tot - 2 * sum_left + (2 * cnt_left - cnt_tot) * x
    }
}

// start: 19:00
fn solve_case_fast(teams: &[Vec<i64>]) -> i64 {
    let mut all_x = vec![];
    for t in teams.iter() {
        for &x in t.iter() {
            all_x.push(x);
        }
    }
    all_x.sort();
    all_x.dedup();
    let mut mteams = vec![];
    let mut mteams_idx = vec![];
    for t in teams.iter() {
        mteams.push(Team::new(t.clone()));
        let mut idxs = vec![];
        for &x in t.iter() {
            let pos = all_x.binary_search(&x).unwrap();
            idxs.push(pos);
        }
        mteams_idx.push(idxs);
    }

    let mut g_left = Group::new(&all_x);
    let mut g_right = Group::new(&all_x);

    let mut res = i64::MAX;
    // recursive function:
    // left_range
    // right_range
    // alive_teams: Vec<usize>
    RecursiveFunction3::new(
        |f, left_r: Range<usize>, right_r: Range<usize>, alive_teams: Vec<usize>| -> () {
            let left_mid = (left_r.start + left_r.end) / 2;

            let real_right_range = right_r.start.max(left_mid)..right_r.end;
            let mut events = vec![];
            for &t_id in alive_teams.iter() {
                let left_cost = mteams[t_id].get_cost(all_x[left_mid]);
                let x_idx = binary_search_first_true(real_right_range.clone(), |i| {
                    let right_cost = mteams[t_id].get_cost(all_x[i]);
                    right_cost > left_cost
                });

                events.push(Event {
                    idx: x_idx,
                    team_id: t_id,
                });
                for &x in mteams_idx[t_id].iter() {
                    g_right.change(x, 1);
                }
            }
            events.sort();

            let mut vals = vec![];
            let mut ev_it = 0;
            for right_mid in right_r.start.max(left_mid)..right_r.end {
                while ev_it < events.len() && events[ev_it].idx <= right_mid {
                    let t_id = events[ev_it].team_id;
                    for &x in mteams_idx[t_id].iter() {
                        g_right.change(x, -1);
                        g_left.change(x, 1);
                    }
                    ev_it += 1;
                }

                let cur_res = g_left.get_cost(left_mid) + g_right.get_cost(right_mid);
                vals.push((cur_res, right_mid));
            }
            for ev in events[ev_it..].iter() {
                let t_id = ev.team_id;
                for &x in mteams_idx[t_id].iter() {
                    g_right.change(x, -1);
                    g_left.change(x, 1);
                }
            }
            for &t_id in alive_teams.iter() {
                for &x in mteams_idx[t_id].iter() {
                    g_left.change(x, -1);
                }
            }

            let (best_val, best_right) = *vals.iter().min().unwrap();
            res = res.min(best_val);
            if left_r.len() <= 1 {
                return;
            }
            let mut alive_left = vec![];
            let mut alive_right = vec![];
            for &t_id in alive_teams.iter() {
                let t = &mteams[t_id];
                let cost_left = t.get_cost(all_x[left_mid]);
                let cost_right = t.get_cost(all_x[best_right]);
                if cost_right >= cost_left {
                    alive_left.push(t_id);
                } else {
                    alive_right.push(t_id);
                }
            }
            for &t_id in alive_right.iter() {
                for &x in mteams_idx[t_id].iter() {
                    g_right.change(x, 1);
                }
            }
            f.call(
                left_r.start..left_mid,
                right_r.start..best_right + 1,
                alive_left.clone(),
            );
            for &t_id in alive_right.iter() {
                for &x in mteams_idx[t_id].iter() {
                    g_right.change(x, -1);
                }
            }
            for &t_id in alive_left.iter() {
                for &x in mteams_idx[t_id].iter() {
                    g_left.change(x, 1);
                }
            }
            f.call(left_mid..left_r.end, best_right..right_r.end, alive_right);
            for &t_id in alive_left.iter() {
                for &x in mteams_idx[t_id].iter() {
                    g_left.change(x, -1);
                }
            }
        },
    )
    .call(0..all_x.len(), 0..all_x.len(), (0..teams.len()).collect());
    res
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let k = input.usize();
        let mut teams = vec![vec![]; k];
        for i in 0..k {
            let m = input.usize();
            teams[i] = input.vec::<i64>(m);
        }
        out.println(solve_case_fast(&teams));
    }
}

fn stress() {
    for it in 1.. {
        dbg!(it);
        let mut rnd = Random::new(it);
        const MAX_TEAMS: usize = 10;
        const MAX_IN_ONE_TEAM: usize = 10;
        const MAX_C: i64 = 100;
        let k = rnd.gen_range(1..MAX_TEAMS);
        let mut teams = vec![vec![]; k];
        let mut ok = true;
        for i in 0..k {
            let cnt = rnd.gen_range(1..MAX_IN_ONE_TEAM);
            for _ in 0..cnt {
                teams[i].push(rnd.gen_range(0..MAX_C));
            }
            if cnt % 2 == 0 {
                ok = false;
            }
        }
        // if !ok {
        //     continue;
        // }
        let res1 = solve_case_slow(&teams);
        let res2 = solve_case_fast(&teams);
        if res1 != res2 {
            dbg!(teams);
            dbg!(res1, res2);
            assert!(false);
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
    const PROBLEM_NAME: &str = "j_joint_relocation";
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
