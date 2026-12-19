#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;
use algo_lib::misc::double_double::DoubleDouble;
use algo_lib::misc::rand::Random;
use algo_lib::misc::vec_apply_delta::ApplyDelta;
use algo_lib::seg_trees::lazy_seg_tree::SegTree;
use algo_lib::seg_trees::seg_tree_trait::SegTreeNode;

type T = DoubleDouble;

struct Solver {
    a: Vec<usize>,
    b: Vec<usize>,
    cur_res: T,
    all_in_prob: Vec<T>,
    n: usize,
    sum_all_in_prob: T,
    st: SegTree<Node>,
    mult: T,
}

#[derive(Clone, Copy, Debug, Default)]
struct Node {
    len: usize,
    sum: T,
    // Leaf values are nondecreasing, so the first is also the minimum.
    first: T,
}

impl SegTreeNode for Node {
    fn join_nodes(l: &Self, r: &Self, context: &Self::Context) -> Self {
        Self {
            len: l.len + r.len,
            sum: l.sum + r.sum,
            first: l.first,
        }
    }

    fn apply_update(node: &mut Self, update: &Self::Update) {
        node.sum += *update * T::from(node.len as f64);
        node.first += *update;
    }

    fn join_updates(current: &mut Self::Update, add: &Self::Update) {
        *current += *add;
    }

    type Update = T;

    type Context = ();
}

impl Solver {
    fn new(a: Vec<usize>, b: Vec<usize>, mult: T) -> Self {
        let mut cur_res = T::from(0.0);
        let n = a.len();
        let mut it = 0;
        for i in 0..n {
            while it < n && b[it] < a[i] {
                it += 1;
            }
            cur_res += T::from(it as f64 / n as f64);
        }
        let all_in_prob = vec![T::from(0.0); n];
        let st = SegTree::new(n, |_| Node {
            len: 1,
            sum: T::from(0.0),
            first: T::ZERO,
        });
        Self {
            a,
            b,
            cur_res,
            all_in_prob,
            n,
            sum_all_in_prob: T::from(0.0),
            st,
            mult,
        }
    }

    fn update_all_in(&mut self, pos: usize, value: T) {
        if value == self.all_in_prob[pos] {
            return;
        }
        // dbg!("update", pos, value);
        let delta = value - self.all_in_prob[pos];
        self.sum_all_in_prob -= self.all_in_prob[pos];
        let b_it = binary_search_first_true(0..self.n, |i| self.b[i] >= self.a[pos]);
        self.cur_res -=
            (T::from(1.0) - self.all_in_prob[pos]) * T::from(b_it as f64 / self.n as f64);
        self.all_in_prob[pos] = value;
        self.cur_res +=
            (T::from(1.0) - self.all_in_prob[pos]) * T::from(b_it as f64 / self.n as f64);
        self.sum_all_in_prob += self.all_in_prob[pos];
        // dbg!(b_it, delta);
        self.st.update(b_it..self.n, delta);
    }

    fn get_answer(&mut self) -> T {
        // dbg!("GET ANS", self.all_in_prob);
        // dbg!(self.cur_res);
        let fold_ev = self.sum_all_in_prob;
        let threshold = self.sum_all_in_prob * self.mult;
        let factor = T::ONE + T::TWO * self.mult;
        let first_all_in = self
            .st
            .find_last_true(0..self.n, |node| node.first * factor <= threshold)
            .map_or(0, |i| i + 1);
        let cnt_all_in = self.n - first_all_in;
        // dbg!(self.sum_all_in_prob, first_all_in);
        let res = self.cur_res * T::from(self.n as f64)
            + fold_ev * T::from((self.n - cnt_all_in) as f64)
            + (self.sum_all_in_prob + self.mult * self.sum_all_in_prob)
                * T::from(cnt_all_in as f64)
            - (self.st.get(first_all_in..self.n).sum * (T::from(2.0) * self.mult + T::from(1.0)));
        res / T::from(self.n as f64) / T::from(self.n as f64)
    }
}

// fn calc_answer(a: &[usize], b: &[usize], mult: T, prob_of_all_in: &[f64]) -> f64 {
//     let n = b.len();
//     let mut res = 0.0;
//     for i in 0..n {
//         let mut sum_all_in_prob = 0.0;
//         let mut sum_all_in_win_prob = 0.0;
//         for j in 0..n {
//             let prob = 1.0 / (n as f64);
//             // dbg!(i, j, prob, prob_of_all_in[j]);
//             {
//                 let call_prob = prob * (1.0 - prob_of_all_in[j]);
//                 if a[j] > b[i] {
//                     res += call_prob;
//                 } else {
//                     // res -= call_prob;
//                 }
//             }
//             sum_all_in_prob += prob * prob_of_all_in[j];
//             if a[j] < b[i] {
//                 sum_all_in_win_prob += prob * prob_of_all_in[j];
//             }
//         }
//         if sum_all_in_prob > 0.0 {
//             let fold_ev = sum_all_in_prob;
//             let sum_all_in_lose_prob = sum_all_in_prob - sum_all_in_win_prob;
//             let call_ev = (1.0 + mult) * sum_all_in_lose_prob - mult * sum_all_in_win_prob;
//             // dbg!(i, sum_all_in_lose_prob, sum_all_in_prob, fold_ev, call_ev);
//             // second chooses, so need to minimize
//             if fold_ev < call_ev {
//                 res += fold_ev;
//             } else {
//                 res += call_ev;
//             }
//         }
//     }
//     // dbg!(res);
//     res / (n as f64)
// }

fn solve_case(a: &[usize], b: &[usize], mult: T) -> f64 {
    solve_case_faster2(a, b, mult).to_f64()
}

// fn solve_case_slow(a: &[usize], b: &[usize], mult: T) -> f64 {
//     let n = a.len();
//     let mut prob_of_all_in = vec![0.0; n];
//     let mut rnd = Random::new(234234);
//     for i in 0..n {
//         prob_of_all_in[i] = rnd.gen_double();
//     }
//     let mut best_prob = prob_of_all_in.clone();
//     let mut res = calc_answer(&a, &b, mult, &prob_of_all_in);
//     const N: usize = 1000;
//     for _it in 0..N {
//         for i in 0..n {
//             prob_of_all_in[i] = rnd.gen_double();
//         }
//         let nres = calc_answer(&a, &b, mult, &prob_of_all_in);
//         if nres > res {
//             res = nres;
//             best_prob = prob_of_all_in.clone();
//         }
//     }
//     prob_of_all_in = best_prob.clone();
//     for _it in 0..N {
//         let idx = rnd.gen_range(0..n);
//         let scale = rnd.gen_range(0..15);
//         let mut delta = 1.0 / (1 << scale) as f64;
//         if rnd.gen_bool() {
//             delta = -delta;
//         }
//         let old_value = prob_of_all_in[idx];
//         prob_of_all_in[idx] += delta;
//         if prob_of_all_in[idx] < 0.0 {
//             prob_of_all_in[idx] = 0.0;
//         }
//         if prob_of_all_in[idx] > 1.0 {
//             prob_of_all_in[idx] = 1.0;
//         }
//         let nres = calc_answer(&a, &b, mult, &prob_of_all_in);
//         if nres > res {
//             res = nres;
//             best_prob = prob_of_all_in.clone();
//         } else {
//             prob_of_all_in[idx] = old_value;
//         }
//     }
//     // dbg!("??", res);
//     // dbg!(prob_of_all_in);
//     for _it in 0..N {
//         let idx1 = rnd.gen_range(0..n);
//         let idx2 = rnd.gen_range(0..n);
//         if idx1 == idx2 {
//             continue;
//         }
//         let scale = rnd.gen_range(0..15);
//         let mut delta = rnd.gen_double() / (1 << scale) as f64;
//         let old_value1 = prob_of_all_in[idx1];
//         prob_of_all_in[idx1] += delta;
//         if prob_of_all_in[idx1] < 0.0 {
//             prob_of_all_in[idx1] = 0.0;
//         }
//         if prob_of_all_in[idx1] > 1.0 {
//             prob_of_all_in[idx1] = 1.0;
//         }
//         let old_value2 = prob_of_all_in[idx2];
//         prob_of_all_in[idx2] -= delta;
//         if prob_of_all_in[idx2] < 0.0 {
//             prob_of_all_in[idx2] = 0.0;
//         }
//         if prob_of_all_in[idx2] > 1.0 {
//             prob_of_all_in[idx2] = 1.0;
//         }
//         let nres = calc_answer(&a, &b, mult, &prob_of_all_in);
//         if nres > res {
//             // dbg!("improved!", nres);
//             res = nres;
//             best_prob = prob_of_all_in.clone();
//         } else {
//             prob_of_all_in[idx1] = old_value1;
//             prob_of_all_in[idx2] = old_value2;
//         }
//     }
//     // dbg!(prob_of_all_in);
//     res
// }

// fn solve_case_faster(a: &[usize], b: &[usize], mult: T) -> f64 {
//     let n = a.len();
//     let mut res = 0.0;
//     let mut try_left = |sz_left: f64| {
//         let mut probs = vec![0.0; n];
//         for i in 0..n {
//             if i as f64 + 1.0 <= sz_left {
//                 probs[i] = 1.0;
//             } else {
//                 probs[i] = sz_left - (i as f64);
//                 break;
//             }
//         }
//         let sz_right = sz_left * (1.0 + mult) / mult;
//         for i in 0..n {
//             if i as f64 + 1.0 <= sz_right {
//                 probs[n - i - 1] += 1.0;
//             } else {
//                 probs[n - i - 1] += sz_right - (i as f64);
//                 break;
//             }
//         }
//         for i in 0..n {
//             if probs[i] > 1.0 {
//                 probs[i] = 1.0;
//             }
//         }
//         let cur_res = calc_answer(a, b, mult, &probs);
//         if cur_res > res {
//             res = cur_res;
//         }
//     };
//     for sz_left in 0..=n {
//         try_left(sz_left as f64);
//     }
//     for sz_right in 0..=n {
//         let sz_left = sz_right as f64 * mult / (1.0 + mult);
//         try_left(sz_left);
//     }
//     res
// }

fn solve_case_faster2(a: &[usize], b: &[usize], mult: T) -> T {
    let n = a.len();
    let mut res = T::from(0.0);
    let mut cands = vec![];
    for sz_left in 0..=n {
        let sz_left = T::from(sz_left as f64);
        let sz_right = sz_left * (T::from(1.0) + mult) / mult;
        cands.push((sz_left, sz_right));
    }
    for sz_right in 0..=n {
        let sz_left = T::from(sz_right as f64) * mult / (T::from(1.0) + mult);
        cands.push((sz_left, T::from(sz_right as f64)));
    }
    cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut solver = Solver::new(a.to_vec(), b.to_vec(), mult);
    res = solver.get_answer();
    // dbg!("START", res);
    let mut left_it = 0;
    let mut right_it = 0;
    for &(left, right) in cands.iter() {
        // dbg!(left);
        while T::from(left_it as f64) + T::from(1.0) < left {
            solver.update_all_in(left_it, T::from(1.0));
            left_it += 1;
        }
        solver.update_all_in(left_it, left - T::from(left_it as f64));
        while T::from(right_it as f64) + T::from(1.0) < right {
            solver.update_all_in(n - right_it - 1, T::from(1.0));
            right_it += 1;
        }
        solver.update_all_in(n - right_it - 1, right - T::from(right_it as f64));
        if left_it + right_it + 1 >= n {
            solver.update_all_in(left_it, T::from(1.0));
        }
        let cur_res = solver.get_answer();

        // dbg!(solver.all_in_prob, cur_res);
        if cur_res > res {
            // dbg!(left, right, cur_res);
            // dbg!(left_it, right_it);
            res = cur_res;
        }
        if left_it + right_it + 1 >= n {
            break;
        }
    }
    res
}

// fn stress() {
//     for it in 67.. {
//         dbg!(it);
//         let mut rnd = Random::new(123 + it);
//         let n = rnd.gen_range(1..5);
//         let mut all = vec![];
//         for i in 0..2 * n {
//             all.push(i);
//         }
//         rnd.shuffle(&mut all);
//         let mut a = all[0..n].to_vec();
//         let mut b = all[n..2 * n].to_vec();
//         a.sort();
//         b.sort();
//         let mult = T::from(rnd.gen_range(1..100) as f64);
//         let res = solve_case_slow(&a, &b, mult);
//         let res_faster = solve_case_faster(&a, &b, mult);
//         let res_faster2 = solve_case_faster2(&a, &b, mult);
//         dbg!(res, res_faster, res_faster2);
//         // dbg!(n, a, b, mult);
//         if res > res_faster + 1e-9 {
//             unreachable!();
//         }
//         if (res_faster - res_faster2).abs() > 1e-6 {
//             unreachable!();
//         }
//     }
// }

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let mult = T::from(input.f64());
        let mut a = input.vec::<usize>(n).sub_from_all(1);
        let mut b = input.vec::<usize>(n).sub_from_all(1);
        a.sort();
        b.sort();
        let res = solve_case(&a, &b, mult);
        out.println(res);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "f";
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
