#[cfg(test)]
pub mod tests {
    use crate::collections::sqrt_decomposition::{Part, SqrtDecomposition, SqrtNode};
    use crate::misc::binary_search::binary_search_first_true;
    use crate::misc::rand::Random;
    use std::time::Instant;

    #[derive(Clone, Default)]
    struct Block {
        sum: i64,
        add: i64,
        len: usize,
        relaxes: usize,
        rebuilds: usize,
    }

    impl SqrtNode for Block {
        type Value = i64;

        fn relax(&mut self, values: &mut [i64]) {
            self.relaxes += 1;
            for x in values {
                *x += self.add;
            }
            self.add = 0;
        }

        fn rebuild(&mut self, values: &[i64]) {
            self.rebuilds += 1;
            self.sum = values.iter().sum();
            self.len = values.len();
        }
    }

    #[test]
    fn deferred_rebuilds() {
        let mut sqrt = SqrtDecomposition::new(vec![0; 8], 3, Block::default());
        let increment = |part: Part<Block>| match part {
            Part::Single(x) => *x += 1,
            Part::Full(_) => unreachable!(),
        };
        for i in [0, 3, 7, 1] {
            sqrt.iter_mut(i..i + 1, increment);
        }
        let mut sums = vec![];
        assert!(sqrt.iter_mut_with_stop(0..8, |part| match part {
            Part::Full(block) => {
                sums.push(block.sum);
                true
            }
            Part::Single(_) => unreachable!(),
        }));
        assert_eq!(sums, [2]);

        // The early exit must leave both unvisited blocks dirty.
        sqrt.iter_mut(4..5, increment);
        sqrt.iter_mut(6..7, increment);
        sqrt.iter_mut(3..8, |part| {
            if let Part::Full(block) = part {
                sums.push(block.sum);
            }
        });
        assert_eq!(sums, [2, 2, 2]);
        sqrt.iter_mut(0..8, |part| match part {
            Part::Full(b) => assert_eq!((b.relaxes, b.rebuilds), (1, 2)),
            Part::Single(_) => unreachable!(),
        });
    }

    #[test]
    fn stop_at_each_part() {
        let expected = [2, 3, 15, 24, 10, 11];
        for stop in 1..=expected.len() + 1 {
            let mut sqrt = SqrtDecomposition::new((1..=12).collect(), 3, Block::default());
            let mut seen = vec![];
            let stopped = sqrt.iter_mut_with_stop(1..11, |part| {
                seen.push(match part {
                    Part::Full(b) => b.sum,
                    Part::Single(x) => *x,
                });
                seen.len() == stop
            });
            assert_eq!(stopped, stop <= expected.len());
            assert_eq!(seen, expected[..stop.min(expected.len())]);
        }
    }

    #[test]
    fn stop_inside_one_block() {
        let mut sqrt = SqrtDecomposition::new(vec![0; 5], 5, Block::default());
        assert!(!sqrt.iter_mut_with_stop(2..2, |_| unreachable!()));
        assert!(sqrt.iter_mut_with_stop(1..4, |part| {
            if let Part::Single(x) = part {
                *x += 1;
            }
            true
        }));
        sqrt.iter_mut(0..5, |part| match part {
            Part::Full(b) => assert_eq!(b.sum, 1),
            Part::Single(_) => unreachable!(),
        });
    }

    #[test]
    fn all_ranges() {
        for n in 0..=12 {
            for size in 1..=n + 2 {
                let mut a = vec![0; n];
                let mut sqrt = SqrtDecomposition::new(a.clone(), size, Block::default());
                for l in 0..=n {
                    for r in l..=n {
                        let mut sum = 0;
                        sqrt.iter_mut(l..r, |part| match part {
                            Part::Full(b) => {
                                sum += b.sum;
                                b.sum += b.len as i64;
                                b.add += 1;
                            }
                            Part::Single(x) => {
                                sum += *x;
                                *x += 1;
                            }
                        });
                        assert_eq!(sum, a[l..r].iter().sum::<i64>());
                        for x in &mut a[l..r] {
                            *x += 1;
                        }
                        let mut full = vec![];
                        sqrt.iter_mut(l..r, |part| {
                            if let Part::Full(b) = part {
                                full.push(b.sum);
                            }
                        });
                        let expected: Vec<i64> = a
                            .chunks(size)
                            .enumerate()
                            .filter(|(id, chunk)| id * size >= l && id * size + chunk.len() <= r)
                            .map(|(_, chunk)| chunk.iter().sum())
                            .collect();
                        assert_eq!(full, expected);
                    }
                }
            }
        }
    }

    #[test]
    pub fn speed() {
        #[derive(Clone, Default)]
        struct SumNode {
            total_sum: i64,
            add_to_each: i64,
            len: usize,
        }

        impl SqrtNode for SumNode {
            type Value = i64;

            fn relax(&mut self, raw_values: &mut [i64]) {
                for val in raw_values.iter_mut() {
                    *val += self.add_to_each;
                }
                self.add_to_each = 0;
            }

            fn rebuild(&mut self, raw_values: &[i64]) {
                self.len = raw_values.len();
                self.total_sum = raw_values.iter().sum();
            }
        }

        // replaced to make tests faster
        let n = 50_000;
        const MAX_VAL: i64 = 1_000_000;
        const BLOCK_SIZE: usize = 333;
        for test_id in 0..5 {
            let mut rnd = Random::new(787788 + test_id);
            let a = rnd.gen_vec(n, 0..MAX_VAL);
            let mut sqrt = SqrtDecomposition::new(a, BLOCK_SIZE, SumNode::default());
            let mut xor = 0;
            let start = Instant::now();
            for _ in 0..n {
                let full_range = rnd.gen_nonempty_range(n);
                if rnd.gen_bool() {
                    // add to elements
                    let add = rnd.gen_range(0..MAX_VAL);
                    sqrt.iter_mut(full_range, |p: Part<SumNode>| match p {
                        Part::Full(node) => {
                            node.add_to_each += add;
                            node.total_sum += add * (node.len as i64);
                        }
                        Part::Single(value) => {
                            *value += add;
                        }
                    });
                } else {
                    let mut res = 0;
                    sqrt.iter_mut(full_range, |p| match p {
                        Part::Full(node) => {
                            res += node.total_sum;
                        }
                        Part::Single(value) => {
                            res += *value;
                        }
                    });
                    xor ^= res;
                }
            }
            println!("xor = {}, time = {:?}", xor, start.elapsed().as_millis());
            if test_id == 0 {
                // assert_eq!(xor, 181294495115647);
            }
        }
    }

    #[test]
    pub fn sorted_values() {
        #[derive(Clone, Default)]
        struct SortedNode {
            sort_values: Vec<i64>,
        }

        impl SqrtNode for SortedNode {
            type Value = i64;

            fn relax(&mut self, _raw_values: &mut [i64]) {}

            fn rebuild(&mut self, raw_values: &[i64]) {
                self.sort_values.clear();
                for x in raw_values.iter() {
                    self.sort_values.push(*x);
                }
                self.sort_values.sort();
            }
        }

        let n = 10_000;
        const MAX_VAL: i64 = 1_000_000;
        const BLOCK_SIZE: usize = 200;
        for test_id in 0..5 {
            let mut rnd = Random::new(787788 + test_id);
            let a = rnd.gen_vec(n, 0..MAX_VAL);
            let mut sqrt = SqrtDecomposition::new(a, BLOCK_SIZE, SortedNode::default());
            let mut xor = 0;
            let start = Instant::now();
            for _ in 0..n {
                let full_range = rnd.gen_nonempty_range(n);
                if rnd.gen_bool() {
                    // add to elements
                    let add = rnd.gen_range(0..MAX_VAL);
                    sqrt.iter_mut(
                        full_range.start..full_range.start + 1,
                        |p: Part<SortedNode>| match p {
                            Part::Full(_node) => {}
                            Part::Single(value) => {
                                *value = add;
                            }
                        },
                    );
                } else {
                    let mut res = 0;
                    let le = rnd.gen_range(0..MAX_VAL);
                    sqrt.iter_mut(full_range, |p| match p {
                        Part::Full(node) => {
                            res += binary_search_first_true(0..node.sort_values.len(), |pos| {
                                node.sort_values[pos] > le
                            });
                        }
                        Part::Single(value) => {
                            res += if *value <= le { 1 } else { 0 };
                        }
                    });
                    xor ^= res;
                }
            }
            println!("xor = {}, time = {:?}", xor, start.elapsed().as_millis());
            if test_id == 0 {
                // assert_eq!(xor, 181294495115647);
            }
        }
    }
}
