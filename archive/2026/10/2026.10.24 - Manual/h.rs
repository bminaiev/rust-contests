#[allow(unused)]
use algo_lib::dbg;
use algo_lib::io::input::Input;
use algo_lib::io::output::Output;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Event {
    time: i128,
    da: i128,
    db: i128,
}

fn solve(input: &mut Input, out: &mut Output) {
    let tc = input.usize();
    for _ in 0..tc {
        let n = input.usize();
        let c1 = input.i128();
        let c2 = input.i128();
        let mut prev_max = 0i128;
        let mut events = vec![];
        events.push(Event {
            time: 0,
            da: c1,
            db: 0,
        });
        for _ in 0..n {
            let time = input.i128();
            let need = input.i128();
            let cur = time + need;
            if cur <= prev_max {
                continue;
            }
            let delta = (cur - prev_max).min(need);
            let base = need - delta;
            prev_max = cur;
            events.push(Event {
                time: 0,
                da: 0,
                db: delta * c2,
            });
            events.push(Event {
                time: base,
                da: -c2,
                db: c2 * base,
            });
            events.push(Event {
                time: base + delta,
                da: c2,
                db: -(delta + base) * c2,
            });
        }
        events.sort();
        let mut best_res = i128::MAX;
        let mut it = 0;
        let mut cur_a = 0;
        let mut cur_b = 0;
        while it < events.len() {
            let cur_time = events[it].time;
            while it < events.len() && events[it].time == cur_time {
                cur_a += events[it].da;
                cur_b += events[it].db;
                it += 1;
            }
            let cur_res = cur_a * cur_time + cur_b;
            best_res = best_res.min(cur_res);
        }
        out.println(best_res);
    }
}

pub(crate) fn run(mut input: Input, mut output: Output) -> bool {
    solve(&mut input, &mut output);
    output.flush();
    true
}

#[cfg(feature = "local")]
fn main() {
    const PROBLEM_NAME: &str = "h";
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
