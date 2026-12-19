use std::collections::VecDeque;
use std::ops::Range;

use algo_lib::collections::array_2d::Array2D;
#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;
use algo_lib::misc::double_double::DoubleDouble;
use algo_lib::misc::rand::Random;

enum SampleResult {
    Just(usize),
    Segment(Range<usize>),
}

struct Sampler {
    mx: usize,
    // probs[n][k][pref_len] == probability the median of k numbers is <= pref_len, 0-indexed
    probs: Vec<Vec<Vec<DoubleDouble>>>,
}

impl Sampler {
    fn new(mx: usize) -> Self {
        let mut c = Array2D::new(DoubleDouble::ZERO, mx + 1, mx + 1);
        c[0][0] = DoubleDouble::new(1.0, 0.0);
        for i in 1..=mx {
            c[i][0] = DoubleDouble::new(1.0, 0.0);
            for j in 1..=i {
                c[i][j] = c[i - 1][j - 1] + c[i - 1][j];
            }
        }
        let mut probs = vec![];

        for n in 0..=mx {
            let mut dp = vec![];
            for k in 0..=n {
                if k % 2 == 0 || !(k + 1).is_power_of_two() {
                    dp.push(vec![]);
                    continue;
                }
                dp.push(vec![DoubleDouble::ZERO; n]);
                let mut sum_ways = DoubleDouble::ZERO;
                for pos in 0..n {
                    // what is probability that median is exactly at pos
                    let left = pos;
                    let right = n - pos - 1;
                    let ways = c[left][k / 2] * c[right][k / 2];
                    sum_ways += ways;
                    dp[k][pos] = ways;
                }
                for pos in 0..n {
                    dp[k][pos] /= sum_ways;
                }
                for pos in 1..n {
                    let tmp = dp[k][pos - 1];
                    dp[k][pos] += tmp;
                }
                // assert!(dp[k][n - 1] <= 1.0 + 1e-9);
            }
            probs.push(dp);
        }

        Self { mx, probs }
    }

    fn sample(&self, n: usize, k: usize, rnd: &mut Random) -> SampleResult {
        if k >= n || n > self.mx {
            if n % 2 == 1 {
                return SampleResult::Just(n / 2);
            } else {
                if rnd.gen_bool() {
                    return SampleResult::Just(n / 2);
                } else {
                    return SampleResult::Just(n / 2 - 1);
                }
            }
        }
        // if n > self.mx {
        //     let prob_ok = (k as f64) / (n as f64);
        //     let mid_size = (1.0 / prob_ok) as usize;
        //     let mid = n / 2;
        //     let left = mid - (mid_size / 2);
        //     let right = (mid + (mid_size / 2)).min(n);
        //     // dbg!(n, k, left, right);
        //     // let sz = right - left;
        //     // let idx = rnd.gen_range(0..sz);
        //     return SampleResult::Segment(left..right);
        // }
        let p = rnd.gen_double();
        let pr = &self.probs[n][k];
        let idx = binary_search_first_true(0..n, |pos| pr[pos].to_f64() >= p);
        SampleResult::Just(idx)
    }
}

fn solve(input: &mut Input, out: &mut Output) {
    let mut sampler = Sampler::new(1000);
    let mut rnd = Random::new(787788);
    let n = input.usize();
    let k = input.usize();
    let n_rounds = input.usize();
    let par_games = input.usize();
    for _ in 0..n_rounds {
        let mut ranges = vec![0..n; par_games];
        for lvl in (0..k).rev() {
            let cnt = (1 << (lvl + 1)) - 1;
            let mut queries = vec![];
            let mut next_ranges = vec![];
            for i in 0..par_games {
                let res = sampler.sample(ranges[i].len(), cnt, &mut rnd);
                match res {
                    SampleResult::Just(idx) => {
                        let pos = ranges[i].start + idx;
                        queries.push(pos + 1);
                        assert!(pos < n);
                        next_ranges.push((ranges[i].start..pos, pos + 1..ranges[i].end));
                    }
                    SampleResult::Segment(seg) => {
                        let pos = rnd.gen_range(0..seg.len()) + seg.start + ranges[i].start;
                        queries.push(pos + 1);
                        assert!(pos < n);
                        next_ranges.push((
                            ranges[i].start..seg.start + ranges[i].start,
                            seg.end + ranges[i].start..ranges[i].end,
                        ));
                    }
                }
            }
            out.println(queries.clone());
            out.flush();
            let res = input.string();
            for i in 0..res.len() {
                let q = queries[i];
                if res[i] == b'=' {
                    ranges[i] = q - 1..q;
                } else if res[i] == b'<' {
                    ranges[i] = next_ranges[i].0.clone();
                } else {
                    ranges[i] = next_ranges[i].1.clone();
                }
            }
        }
        let mut ans = vec![];
        for i in 0..par_games {
            let mut idx = ranges[i].start;
            if ranges[i].len() > 1 {
                idx = rnd.gen_range(ranges[i].start..ranges[i].end);
            }
            // assert!(idx < n, "idx = {}, range = {:?}", idx, ranges[i]);
            ans.push(idx + 1);
        }
        out.println(ans);
        out.flush();
    }
}

#[derive(Clone)]
struct QueueItem {
    range: Range<usize>,
    lvl: usize,
}

fn stress() {
    let sampler = Sampler::new(100);
    let mut rnd = Random::new(787788);
    let n = 1000;
    let lvls = 5;
    let mut ways = vec![0; n];
    for _ in 0..100_000 {
        let mut queue = VecDeque::new();
        queue.push_back(QueueItem {
            range: 0..n,
            lvl: lvls,
        });
        while let Some(item) = queue.pop_front() {
            let k = (1 << (item.lvl + 1)) - 1;
            let sz = item.range.len();
            if sz == 0 {
                continue;
            }
            let res = sampler.sample(sz, k, &mut rnd);
            match res {
                SampleResult::Just(idx) => {
                    assert!(idx < sz);
                    let pos = item.range.start + idx;
                    ways[pos] += 1;
                    if item.lvl == 0 {
                        continue;
                    }
                    queue.push_back(QueueItem {
                        range: item.range.start..pos,
                        lvl: item.lvl - 1,
                    });
                    queue.push_back(QueueItem {
                        range: pos + 1..item.range.end,
                        lvl: item.lvl - 1,
                    });
                }
                SampleResult::Segment(seg) => {
                    let pos = rnd.gen_range(0..seg.len()) + seg.start + item.range.start;
                    ways[pos] += 1;
                    if item.lvl == 0 {
                        continue;
                    }
                    queue.push_back(QueueItem {
                        range: item.range.start..seg.start + item.range.start,
                        lvl: item.lvl - 1,
                    });
                    queue.push_back(QueueItem {
                        range: seg.end + item.range.start..item.range.end,
                        lvl: item.lvl - 1,
                    });
                }
            }
            // assert!(idx < sz);
            // let pos = item.range.start + idx;
            // ways[pos] += 1;
            // if item.lvl == 0 {
            //     continue;
            // }
            // queue.push_back(QueueItem {
            //     range: item.range.start..pos,
            //     lvl: item.lvl - 1,
            // });
            // queue.push_back(QueueItem {
            //     range: pos + 1..item.range.end,
            //     lvl: item.lvl - 1,
            // });
        }
    }
    for i in 0..n {
        dbg!(i, ways[i]);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "g_gentleman_s_agreement";
    #[allow(unused)]
    use algo_lib::misc::dragon::run_dragon;
    use algo_lib::tester::helper::*;

    // run_tests(PROBLEM_NAME, run);
    // run_single_test(PROBLEM_NAME, run, "1");
    // run_stress(stress);
    run_locally(run);
    // run_dragon(solve, "W", 1..2);
}
//END MAIN

#[cfg(not(feature = "local"))]
fn main() {
    let input = algo_lib::io::input::Input::new_stdin();
    let mut output = algo_lib::io::output::Output::new_stdout();
    run(input, output);
}
