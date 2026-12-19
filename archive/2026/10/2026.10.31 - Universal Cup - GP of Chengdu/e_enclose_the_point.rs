use std::collections::HashMap;

#[allow(unused)]
use algo_lib::dbg;
use algo_lib::geometry::convex_hull::convex_hull;
use algo_lib::geometry::point::PointT;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;
use algo_lib::misc::rand::Random;

type Point = PointT<i64>;

struct Solver {
    hm: HashMap<Point, usize>,
    hull: Vec<Point>,
    extra_points: Vec<Point>,
}

impl Solver {
    fn new(points: &[Point]) -> Self {
        let mut hm = HashMap::new();
        for (i, p) in points.iter().enumerate() {
            hm.insert(*p, i);
        }
        let hull = convex_hull(points);
        let mut extra_points = vec![];
        if hull.len() == 4 {
            for p in points.iter() {
                if Point::vect_mul(&hull[0], &hull[2], p) != 0
                    && Point::vect_mul(&hull[1], &hull[3], p) != 0
                {
                    extra_points.push(*p);
                }
            }
            extra_points.truncate(1);
        }
        Self {
            hm,
            hull,
            extra_points,
        }
    }

    fn is_answer(&self, a: &[Point], p: Point) -> bool {
        for i in 0..a.len() {
            let p1 = a[i];
            let p2 = a[(i + 1) % a.len()];
            if Point::vect_mul(&p1, &p2, &p) <= 0 {
                return false;
            }
        }
        true
    }

    fn conv_answer(&self, a: &[Point]) -> Vec<usize> {
        let mut res = vec![];
        for p in a.iter() {
            res.push(self.hm[p]);
        }
        res
    }

    fn try_answer(&self, a: &[Point], p: Point) -> Option<Vec<usize>> {
        if self.is_answer(a, p) {
            return Some(self.conv_answer(a));
        }
        None
    }

    fn get_ans(&self, p: Point) -> Option<Vec<usize>> {
        let hs = self.hull.len();
        if hs < 3 {
            return None;
        }
        if hs == 3 {
            return self.try_answer(&self.hull, p);
        }
        let idx = binary_search_first_true(0..self.hull.len(), |idx| {
            Point::vect_mul(&self.hull[0], &self.hull[idx], &p) <= 0
        });
        if idx <= 1 || idx == self.hull.len() {
            return None;
        }
        // should be inside [0, idx - 1, idx] triangle?
        if !inside_triange_or_boundary(&[self.hull[0], self.hull[idx - 1], self.hull[idx]], p) {
            return None;
        }
        {
            // if on the boundary of the convex hull, then no answer
            if Point::vect_mul(&self.hull[idx - 1], &self.hull[idx], &p) == 0 {
                return None;
            }
            if idx == self.hull.len() - 1
                && Point::vect_mul(&self.hull[idx], &self.hull[0], &p) == 0
            {
                return None;
            }
            if idx == 2 && Point::vect_mul(&self.hull[0], &self.hull[1], &p) == 0 {
                return None;
            }
        }
        // strictly inside convex hull
        if hs == 4 {
            for i in 0..4 {
                let tmp = [self.hull[i], self.hull[(i + 1) % 4], self.hull[(i + 2) % 4]];
                if let Some(ans) = self.try_answer(&tmp, p) {
                    return Some(ans);
                }
                if !self.extra_points.is_empty() {
                    let tmp2 = [self.hull[i], self.hull[(i + 1) % 4], self.extra_points[0]];
                    if let Some(ans) = self.try_answer(&tmp2, p) {
                        return Some(ans);
                    }
                }
            }
            let res = self.try_answer(&self.hull, p);
            assert!(res.is_some());
            assert!(res.as_ref().unwrap().len() == 4);
            return res;
        }
        assert!(hs >= 5);
        let base = 4.max(idx + 1).min(hs - 1);
        let to_check = [
            self.hull[0],
            self.hull[base - 3],
            self.hull[base - 2],
            self.hull[base - 1],
            self.hull[base],
        ];
        assert!(to_check.len() == 5);
        for i in 0..5 {
            for j in i + 1..5 {
                for k in j + 1..5 {
                    let tmp = [to_check[i], to_check[j], to_check[k]];
                    if let Some(ans) = self.try_answer(&tmp, p) {
                        return Some(ans);
                    }
                }
            }
        }
        // we should have always found triangle
        unreachable!()
    }
}

fn inside_triange_or_boundary(a: &[Point], p: Point) -> bool {
    for i in 0..a.len() {
        let p1 = a[i];
        let p2 = a[(i + 1) % a.len()];
        if Point::vect_mul(&p1, &p2, &p) < 0 {
            return false;
        }
    }
    true
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let q = input.usize();
        let mut a = vec![];
        for _ in 0..n {
            let x = input.i64();
            let y = input.i64();
            a.push(Point::new(x, y));
        }
        let solver = Solver::new(&a);
        for _ in 0..q {
            let x = input.i64();
            let y = input.i64();
            let p = Point::new(x, y);
            if let Some(mut ans) = solver.get_ans(p) {
                out.println(ans.len());
                for i in 0..ans.len() {
                    ans[i] += 1;
                }
                out.println(ans);
            } else {
                out.println(-1);
            }
        }
    }
}

fn solve_slow(a: &[Point], p: Point) -> usize {
    let n = a.len();
    let mut res = usize::MAX;
    for mask in 0..(1 << n) {
        let mut b = vec![];
        for i in 0..n {
            if (((1 << i) & mask) != 0) {
                b.push(a[i]);
            }
        }
        if let Some(ans) = Solver::new(&b).get_ans(p) {
            res = res.min(ans.len());
        }
    }
    res
}

fn stress() {
    for it in 1.. {
        dbg!(it);
        let mut rnd = Random::new(123 + it);
        let n = rnd.gen_range(3..15);
        let mut gen_pt = || -> Point {
            const N: i64 = 5;
            let x = rnd.gen_range(-N..N);
            let y = rnd.gen_range(-N..N);
            Point::new(x, y)
        };
        let mut a = vec![];
        for _ in 0..n {
            let np = gen_pt();
            if a.contains(&np) {
                continue;
            }
            a.push(np);
        }
        let mut solver = Solver::new(&a);
        // for pp in a.iter() {
        //     dbg!(pp);
        // }
        let p = gen_pt();
        // dbg!("QUERY", p);
        let ans = solver.get_ans(p);
        dbg!(ans);
        let ans2 = solve_slow(&a, p);
        if ans2 == usize::MAX {
            assert!(ans.is_none());
        } else {
            assert!(ans.is_some());
            assert!(ans.as_ref().unwrap().len() == ans2);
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
    const PROBLEM_NAME: &str = "e_enclose_the_point";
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
