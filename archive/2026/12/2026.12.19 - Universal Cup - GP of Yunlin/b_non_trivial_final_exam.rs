use std::time::Instant;

use algo_lib::collections::sqrt_decomposition::{Part, SqrtDecomposition, SqrtNode};
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::geometry::convex_hull_trick::{ConvexHullTrick, Line};
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::rand::Random;

#[derive(Clone, Copy, Debug)]
struct Item {
    a: i64,
    b: i64,
}

fn solve_slow(mut a: Vec<Item>) -> Vec<i64> {
    let n = a.len();
    let mut res = vec![i64::MIN; n];
    a.sort_by_key(|i| -i.b);
    for mask in 1usize..(1 << n) {
        let mut take = 0;
        let mut sum = 0;
        for i in 0..n {
            if ((1 << i) & mask) != 0 {
                sum += a[i].a - a[i].b * take as i64;
                take += 1;
            }
        }
        res[take - 1] = res[take - 1].max(sum);
    }
    res
}

fn solve_fast(mut a: Vec<Item>) -> Vec<i64> {
    let mut res = vec![];
    let n = a.len();
    let mut used = vec![false; n];
    a.sort_by_key(|i| -i.b);
    let mut mask = 0;
    let get_cost = |mask: usize| -> i64 {
        let mut take = 0;
        let mut sum = 0;
        for i in 0..n {
            if ((1 << i) & mask) != 0 {
                sum += a[i].a - a[i].b * take as i64;
                take += 1;
            }
        }
        sum
    };
    for _ in 0..n {
        let mut best = i64::MIN;
        let mut best_i = 0;
        for i in 0..n {
            if used[i] {
                continue;
            }
            let cur_cost = get_cost(mask | (1 << i));
            if cur_cost > best {
                best = cur_cost;
                best_i = i;
            }
        }
        used[best_i] = true;
        mask |= 1 << best_i;
        res.push(best);
    }
    res
}

fn solve_fast2(mut a: Vec<Item>) -> Vec<i64> {
    let n = a.len();
    a.sort_by_key(|i| -i.b);
    // let mut used = vec![false; n];
    let mut res = vec![];
    let mut cur_cost = vec![0; n];
    for i in 0..n {
        cur_cost[i] = a[i].a;
    }
    let mut cur_res = 0;
    for _ in 0..n {
        let mut bi = n;
        let mut bcost = i64::MIN;
        for i in 0..n {
            if cur_cost[i] > bcost {
                bcost = cur_cost[i];
                bi = i;
            }
        }
        assert_ne!(bi, n);
        cur_res += cur_cost[bi];
        cur_cost[bi] = i64::MIN / 2;

        for i in bi + 1..n {
            cur_cost[i] -= a[i].b;
        }
        let my_bi = a[bi].b;
        for i in 0..bi {
            cur_cost[i] -= my_bi;
        }

        res.push(cur_res);
    }
    res
}

#[derive(Clone, Copy, Default)]
struct ItemIdx {
    a: i64,
    b: i64,
    idx: usize,
}

#[derive(Clone, Default)]
struct Node {
    chull: ConvexHullTrick,
    add: i64,
    mult: i64,
}

impl Node {
    fn get_max_value(&mut self) -> ItemIdx {
        let best = self.chull.get_iter(self.mult);
        ItemIdx {
            a: best.a * self.mult + self.add + best.b,
            b: 0,
            idx: best.id,
        }
    }
}

impl SqrtNode for Node {
    type Value = ItemIdx;

    fn relax(&mut self, raw_values: &mut [Self::Value]) {
        let sz = raw_values.len();
        for i in 0..sz {
            raw_values[i].a -= self.mult * raw_values[i].b;
            raw_values[i].a += self.add;
        }
        self.mult = 0;
        self.add = 0;
    }

    fn rebuild(&mut self, raw_values: &[Self::Value]) {
        let chull: Vec<_> = raw_values
            .iter()
            .map(|v| Line {
                a: -v.b,
                b: v.a,
                id: v.idx,
            })
            .collect();
        self.chull = ConvexHullTrick::new(chull);
        self.mult = 0;
    }
}

fn solve_fast3(mut a: Vec<Item>) -> Vec<i64> {
    let n = a.len();
    a.sort_by_key(|i| -i.b);
    // for item in a.iter() {
    //     dbg!(item);
    // }
    // let mut used = vec![false; n];
    let mut res = vec![];
    let mut cur_cost = vec![0; n];
    for i in 0..n {
        cur_cost[i] = a[i].a;
    }
    let mut cur_res = 0;

    let mut raw_values = vec![];
    for i in 0..n {
        raw_values.push(ItemIdx {
            a: cur_cost[i],
            b: a[i].b,
            idx: i,
        });
    }
    const BLOCK_SIZE: usize = 150;
    let mut sqrt = SqrtDecomposition::new(raw_values, BLOCK_SIZE, Node::default());

    for _ in 0..n {
        let mut bitem = ItemIdx {
            a: i64::MIN,
            b: 0,
            idx: n,
        };
        let mut bcost = i64::MIN;

        sqrt.iter_mut(0..n, |blck| match blck {
            Part::Full(b) => {
                let max_value = b.get_max_value();
                if max_value.a > bcost {
                    bcost = max_value.a;
                    bitem = max_value;
                }
            }
            Part::Single(_) => {
                unreachable!()
            }
        });

        assert_ne!(bcost, i64::MIN);
        cur_res += bitem.a;

        let pos = bitem.idx;
        sqrt.iter_mut(pos..pos + 1, |blck| match blck {
            Part::Full(b) => {
                b.add = i64::MIN / 2;
            }
            Part::Single(val) => {
                val.a = i64::MIN / 2;
            }
        });

        sqrt.iter_mut(pos + 1..n, |blck| match blck {
            Part::Full(b) => {
                b.mult += 1;
            }
            Part::Single(val) => {
                val.a -= val.b;
            }
        });

        let my_bi = a[pos].b;

        sqrt.iter_mut(0..pos, |blck| match blck {
            Part::Full(b) => {
                b.add -= my_bi;
            }
            Part::Single(val) => {
                val.a -= my_bi;
            }
        });

        res.push(cur_res);
    }
    res
}

fn solve(input: &mut Input, out: &mut Output) {
    let n = input.usize();
    let mut a = vec![];
    for _ in 0..n {
        a.push(Item {
            a: input.i64(),
            b: input.i64(),
        });
    }
    let res = solve_fast3(a);
    out.println(res);
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

fn stress2() {
    for it in 1.. {
        let mut rnd = Random::new(it);
        const MAX_V: i64 = 1_000_000_000;
        dbg!(it);
        let n = 200_000;
        let mut items = vec![];
        for _ in 0..n {
            items.push(Item {
                a: rnd.gen_range(0..MAX_V),
                b: rnd.gen_range(0..MAX_V),
            });
        }
        let start = Instant::now();
        let res_fast = solve_fast3(items.clone());
        dbg!(start.elapsed());
    }
}

fn stress() {
    for it in 3.. {
        dbg!(it);
        let mut rnd = Random::new(it);
        const MAX_N: usize = 500;
        const MAX_V: i64 = 100;
        let n = rnd.gen_range(1..MAX_N);
        let mut items = vec![];
        for _ in 0..n {
            items.push(Item {
                a: rnd.gen_range(0..MAX_V),
                b: rnd.gen_range(0..MAX_V),
            });
        }
        let res_slow = solve_fast3(items.clone());
        let res_fast = solve_fast2(items.clone());
        assert_eq!(res_slow, res_fast);
        assert_eq!(solve_fast3(items), res_fast);
        // dbg!(res_slow, res_fast);
    }
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "b_non_trivial_final_exam";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    // run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "2");
    run_stress(stress2);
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
