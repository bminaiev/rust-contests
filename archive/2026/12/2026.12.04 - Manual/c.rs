#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;
use algo_lib::misc::binary_search::binary_search_first_true;
use algo_lib::misc::rand::Random;

struct Solver<'a> {
    input: &'a mut Input,
    output: &'a mut Output,
    tot_req: usize,
    result: Vec<usize>,
    rnd: Random,
}

impl<'a> Solver<'a> {
    fn new(input: &'a mut Input, output: &'a mut Output) -> Self {
        Self {
            input,
            output,
            tot_req: 0,
            result: vec![],
            rnd: Random::new(787788),
        }
    }

    fn is_cactus(&mut self, prev_ver: usize, edges: Vec<(usize, usize)>) -> (bool, usize) {
        self.tot_req += 1;
        self.output.print("? ");
        let mut query = vec![prev_ver, edges.len()];
        for (fr, to) in edges {
            query.push(fr + 1);
            query.push(to + 1);
        }
        self.output.println(query);
        self.output.flush();
        let res = self.input.i32();
        assert!(res == 0 || res == 1);
        (res == 1, self.tot_req)
    }

    fn same_side(&mut self, root: usize, y: usize, z: usize) -> bool {
        !self.is_cactus(0, vec![(root, y), (root, z)]).0
    }

    fn go(&mut self, mut vertices: Vec<usize>) {
        let sz = vertices.len();
        if sz < 2 {
            return;
        }
        if sz == 2 {
            self.result.push(vertices[0] + 1);
            self.result.push(vertices[1] + 1);
            return;
        }
        loop {
            self.rnd.shuffle(&mut vertices);
            for &root in vertices.iter() {
                let x = vertices[self.rnd.gen_range(0..sz)];
                let y = vertices[self.rnd.gen_range(0..sz)];
                if root == x || root == y || x == y {
                    continue;
                }
                if !self.same_side(root, x, y) {
                    let mut versions = vec![(0, vec![])];
                    for &v in vertices.iter() {
                        if v == root {
                            continue;
                        }
                        let last_version = versions.last().unwrap().0;
                        let res = self.is_cactus(last_version, vec![(root, v)]);
                        if res.0 {
                            versions.push((res.1, vec![v]));
                        } else {
                            let idx = binary_search_first_true(0..versions.len(), |i| {
                                let version = versions[i].0;
                                !self.is_cactus(version, vec![(root, v)]).0
                            });
                            versions[idx].1.push(v);
                        }
                    }
                    for (_, mut group) in versions.into_iter() {
                        group.push(root);
                        self.go(group);
                    }
                    return;
                }
            }
        }
    }

    fn solve(&mut self) {
        let n = self.input.usize();
        let all_vertices: Vec<usize> = (0..n).collect();
        self.go(all_vertices);

        assert_eq!(self.result.len(), (n - 1) * 2);
        self.output.print("! ");
        self.output.println(self.result.clone());
        self.output.flush();
    }
}

fn solve(input: &mut Input, out: &mut Output) {
    let mut solver = Solver::new(input, out);
    solver.solve();
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "c";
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
