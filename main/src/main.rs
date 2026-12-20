use std::time::Instant;

use crate::algo_lib::collections::sqrt_decomposition::{Part, SqrtDecomposition, SqrtNode};

use crate::algo_lib::geometry::convex_hull_trick::{ConvexHullTrick, Line};
use crate::algo_lib::io::input::Input;
use crate::algo_lib::io::output::Output;
use crate::algo_lib::misc::rand::Random;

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


//END MAIN


fn main() {
    let input = crate::algo_lib::io::input::Input::new_stdin();
    let mut output = crate::algo_lib::io::output::Output::new_stdout();
    run(input, output);
}
pub mod algo_lib {
pub mod collections {
pub mod sqrt_decomposition {
//! ```
//! use algo_lib::collections::sqrt_decomposition::{Part, SqrtDecomposition, SqrtNode};
//!
//! #[derive(Clone)]
//! struct Sum(i64);
//! impl SqrtNode for Sum {
//!     type Value = i64;
//!     fn relax(&mut self, _: &mut [i64]) {}
//!     fn rebuild(&mut self, values: &[i64]) { self.0 = values.iter().sum(); }
//! }
//!
//! let mut sqrt = SqrtDecomposition::new(vec![1, 2, 3, 4], 2, Sum(0));
//! sqrt.iter_mut(0..1, |part| {
//!     if let Part::Single(x) = part { *x += 10; }
//! });
//! let mut sum = 0;
//! sqrt.iter_mut(0..3, |part| match part {
//!     Part::Full(block) => sum += block.0,
//!     Part::Single(x) => sum += *x,
//! });
//! assert_eq!(sum, 16);
//!
//! let mut prefix = 0;
//! let stopped = sqrt.iter_mut_with_stop(0..4, |part| {
//!     prefix += match part { Part::Full(b) => b.0, Part::Single(x) => *x };
//!     prefix >= 10
//! });
//! assert!(stopped);
//! assert_eq!(prefix, 13); // Stopped after the first block.
//! ```

use std::collections::BTreeSet;
use std::ops::Range;

pub trait SqrtNode: Clone {
    type Value: Clone;

    /// Apply pending updates to the raw values before the first partial access.
    fn relax(&mut self, raw_values: &mut [Self::Value]);
    /// Build the block initially and after partial accesses, before its next full visit.
    fn rebuild(&mut self, raw_values: &[Self::Value]);
}

pub struct SqrtDecomposition<T: SqrtNode> {
    raw_values: Vec<T::Value>,
    block_size: usize,
    blocks: Vec<T>,
    dirty: BTreeSet<usize>,
}

pub enum Part<'a, T: SqrtNode> {
    Full(&'a mut T),
    Single(&'a mut T::Value),
}

impl<T: SqrtNode> SqrtDecomposition<T> {
    pub fn new(raw_values: Vec<T::Value>, block_size: usize, empty_block: T) -> Self {
        assert!(block_size > 0);
        let blocks = raw_values
            .chunks(block_size)
            .map(|values| {
                let mut block = empty_block.clone();
                block.rebuild(values);
                block
            })
            .collect();
        Self {
            raw_values,
            block_size,
            blocks,
            dirty: BTreeSet::new(),
        }
    }

    fn full_blocks(&self, range: &Range<usize>) -> Range<usize> {
        let end = if range.end == self.raw_values.len() {
            self.blocks.len()
        } else {
            range.end / self.block_size
        };
        range.start.div_ceil(self.block_size)..end
    }

    fn block_range(&self, id: usize) -> Range<usize> {
        let start = id * self.block_size;
        start..(start + self.block_size).min(self.raw_values.len())
    }

    fn partial(&mut self, range: Range<usize>, f: &mut impl FnMut(Part<T>) -> bool) -> bool {
        let id = range.start / self.block_size;
        if self.dirty.insert(id) {
            let all = self.block_range(id);
            self.blocks[id].relax(&mut self.raw_values[all]);
        }
        self.raw_values[range]
            .iter_mut()
            .any(|x| f(Part::Single(x)))
    }

    fn full(&mut self, mut ids: Range<usize>, f: &mut impl FnMut(Part<T>) -> bool) -> bool {
        if ids.is_empty() {
            return false;
        }
        let mut visit = |block: &mut T| f(Part::Full(block));
        if !self.dirty.is_empty() {
            let mut dirty = self.dirty.extract_if(ids.clone(), |_| true);
            while let Some(id) = dirty.next() {
                if self.blocks[ids.start..id].iter_mut().any(&mut visit) {
                    // The next dirty block was extracted but never visited.
                    drop(dirty);
                    self.dirty.insert(id);
                    return true;
                }
                let start = id * self.block_size;
                let end = (start + self.block_size).min(self.raw_values.len());
                self.blocks[id].rebuild(&self.raw_values[start..end]);
                ids.start = id;
            }
        }
        self.blocks[ids].iter_mut().any(visit)
    }

    pub fn iter_mut<F: FnMut(Part<T>)>(&mut self, range: Range<usize>, mut f: F) {
        self.iter_mut_with_stop(range, |part| {
            f(part);
            false
        });
    }

    /// Visit parts from left to right. Stop and return `true` as soon as `f` returns `true`.
    pub fn iter_mut_with_stop<F: FnMut(Part<T>) -> bool>(
        &mut self,
        range: Range<usize>,
        mut f: F,
    ) -> bool {
        if range.is_empty() {
            return false;
        }
        let full = self.full_blocks(&range);
        let left_end = (full.start * self.block_size).min(range.end);
        let right_start = (full.end * self.block_size).max(left_end);
        if range.start < left_end && self.partial(range.start..left_end, &mut f) {
            return true;
        }
        if self.full(full, &mut f) {
            return true;
        }
        right_start < range.end && self.partial(right_start..range.end, &mut f)
    }
}
}
}
pub mod geometry {
pub mod convex_hull_trick {
//! ```
//! use algo_lib::geometry::convex_hull_trick::{ConvexHullTrick, Line};
//!
//! let mut hull = ConvexHullTrick::new(vec![
//!     Line { a: -1, b: 3, id: 0 },
//!     Line { a: 2, b: 0, id: 1 },
//! ]);
//! let best = hull.get(4); // Line maximizing a*x + b at x = 4.
//! assert_eq!((best.id, best.eval(4)), (1, 8));
//!
//! // get_iter takes non-decreasing x until iter_reset().
//! assert_eq!(hull.get_iter(0).id, 0);
//! assert_eq!(hull.get_iter(2).id, 1);
//! hull.iter_reset();
//! assert_eq!(hull.get_iter(0).id, 0);
//! ```

use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Line {
    pub a: i64,
    pub b: i64,
    pub id: usize,
}

impl Line {
    pub fn eval(&self, x: i64) -> i128 {
        self.a as i128 * x as i128 + self.b as i128
    }

    fn last_best_x(&self, next: &Self) -> i128 {
        (self.b as i128 - next.b as i128).div_euclid(next.a as i128 - self.a as i128)
    }

    fn below_chord(&self, left: &Self, right: &Self) -> bool {
        // Shift intercepts into u64. The weights sum to at most u64::MAX.
        let y = |l: &Line| l.b.abs_diff(i64::MIN) as u128;
        let dl = self.a.abs_diff(left.a) as u128;
        let dr = self.a.abs_diff(right.a) as u128;
        y(self) * (dl + dr) <= y(left) * dr + y(right) * dl
    }
}

#[derive(Clone, Default)]
pub struct ConvexHullTrick {
    hull: Vec<(i128, Line)>,
    pos: usize,
    current: (i128, Line),
}

impl ConvexHullTrick {
    // Only prefix maxima of b can win at x <= 0, and suffix maxima at x > 0.
    fn candidates(lines: &mut [Line]) -> [&[Line]; 2] {
        let mut left = 0;
        let mut peak = 0;
        for i in 1..lines.len() {
            if lines[i].b > lines[left].b {
                left += 1;
                lines[left] = lines[i];
                peak = i;
            }
        }
        let mut right = lines.len();
        for i in (peak + 1..lines.len()).rev() {
            if right == lines.len() || lines[i].b > lines[right].b {
                right -= 1;
                lines[right] = lines[i];
            }
        }
        [&lines[1..=left], &lines[right..]]
    }

    pub fn new(mut lines: Vec<Line>) -> Self {
        assert!(!lines.is_empty());
        lines.sort_unstable_by_key(|l| l.a);
        lines.dedup_by(|next, prev| {
            if next.a != prev.a {
                return false;
            }
            if (next.b, Reverse(next.id)) > (prev.b, Reverse(prev.id)) {
                *prev = *next;
            }
            true
        });

        let mut hull = vec![];
        let mut last = lines[0];
        for part in Self::candidates(&mut lines) {
            for &line in part {
                let right = part.last().unwrap();
                if line.a != right.a && line.below_chord(&last, right) {
                    continue;
                }
                let mut end = last.last_best_x(&line);
                while let Some(&(x, prev)) = hull.last() {
                    if x < end {
                        break;
                    }
                    hull.pop();
                    last = prev;
                    end = last.last_best_x(&line);
                }
                hull.push((end, last));
                last = line;
            }
        }
        hull.push((i128::MAX, last));
        Self {
            current: hull[0],
            hull,
            pos: 0,
        }
    }

    pub fn get(&self, x: i64) -> Line {
        let pos = self.hull.partition_point(|&(end, _)| end < x as i128);
        self.hull[pos].1
    }

    #[inline]
    pub fn get_iter(&mut self, x: i64) -> Line {
        assert!(!self.hull.is_empty());
        while self.current.0 < x as i128 {
            self.pos += 1;
            self.current = self.hull[self.pos];
        }
        self.current.1
    }

    pub fn iter_reset(&mut self) {
        self.pos = 0;
        self.current = self.hull.first().copied().unwrap_or_default();
    }
}
}
}
pub mod io {
pub mod input {
use std::fmt::Debug;
use std::io::Read;
use std::marker::PhantomData;
use std::path::Path;
use std::str::FromStr;

pub struct Input {
    input: Box<dyn Read>,
    buf: Vec<u8>,
    at: usize,
    buf_read: usize,
}

macro_rules! read_integer_fun {
    ($t:ident) => {
        #[allow(unused)]
        pub fn $t(&mut self) -> $t {
            self.read_integer()
        }
    };
}

impl Input {
    const DEFAULT_BUF_SIZE: usize = 4096;

    ///
    /// Using with stdin:
    /// ```no_run
    /// use algo_lib::io::input::Input;
    /// let stdin = std::io::stdin();
    /// let input = Input::new(Box::new(stdin));
    /// ```
    ///
    /// For read files use ``new_file`` instead.
    ///
    ///
    pub fn new(input: Box<dyn Read>) -> Self {
        Self {
            input,
            buf: vec![0; Self::DEFAULT_BUF_SIZE],
            at: 0,
            buf_read: 0,
        }
    }

    pub fn new_stdin() -> Self {
        let stdin = std::io::stdin();
        Self::new(Box::new(stdin))
    }

    pub fn new_file<P: AsRef<Path>>(path: P) -> Self {
        let file = std::fs::File::open(&path)
            .unwrap_or_else(|_| panic!("Can't open file: {:?}", path.as_ref().as_os_str()));
        Self::new(Box::new(file))
    }

    pub fn new_with_size(input: Box<dyn Read>, buf_size: usize) -> Self {
        Self {
            input,
            buf: vec![0; buf_size],
            at: 0,
            buf_read: 0,
        }
    }

    pub fn new_file_with_size<P: AsRef<Path>>(path: P, buf_size: usize) -> Self {
        let file = std::fs::File::open(&path)
            .unwrap_or_else(|_| panic!("Can't open file: {:?}", path.as_ref().as_os_str()));
        Self::new_with_size(Box::new(file), buf_size)
    }

    pub fn get(&mut self) -> Option<u8> {
        if self.refill_buffer() {
            let res = self.buf[self.at];
            self.at += 1;
            Some(res)
        } else {
            None
        }
    }

    pub fn peek(&mut self) -> Option<u8> {
        if self.refill_buffer() {
            Some(self.buf[self.at])
        } else {
            None
        }
    }

    pub fn skip_whitespace(&mut self) {
        while let Some(b) = self.peek() {
            if !char::from(b).is_whitespace() {
                return;
            }
            self.get();
        }
    }

    pub fn next_token(&mut self) -> Option<Vec<u8>> {
        self.skip_whitespace();
        let mut res = Vec::new();
        while let Some(c) = self.get() {
            if char::from(c).is_whitespace() {
                break;
            }
            res.push(c);
        }
        if res.is_empty() {
            None
        } else {
            Some(res)
        }
    }

    //noinspection RsSelfConvention
    pub fn is_exhausted(&mut self) -> bool {
        self.peek().is_none()
    }

    pub fn has_more_elements(&mut self) -> bool {
        !self.is_exhausted()
    }

    pub fn read<T: Readable>(&mut self) -> T {
        T::read(self)
    }

    pub fn vec<T: Readable>(&mut self, size: usize) -> Vec<T> {
        let mut res = Vec::with_capacity(size);
        for _ in 0usize..size {
            res.push(self.read());
        }
        res
    }

    pub fn string_vec(&mut self, size: usize) -> Vec<Vec<u8>> {
        let mut res = Vec::with_capacity(size);
        for _ in 0usize..size {
            res.push(self.string());
        }
        res
    }

    pub fn read_line(&mut self) -> String {
        let mut res = String::new();
        while let Some(c) = self.get() {
            if c == b'\n' {
                break;
            }
            if c == b'\r' {
                if self.peek() == Some(b'\n') {
                    self.get();
                }
                break;
            }
            res.push(c.into());
        }
        res
    }

    #[allow(clippy::should_implement_trait)]
    pub fn into_iter<T: Readable>(self) -> InputIterator<T> {
        InputIterator {
            input: self,
            phantom: Default::default(),
        }
    }

    fn read_integer<T: FromStr + Debug>(&mut self) -> T
    where
        <T as FromStr>::Err: Debug,
    {
        let res = self.read_string();
        res.parse::<T>().unwrap()
    }

    fn read_string(&mut self) -> String {
        match self.next_token() {
            None => {
                panic!("Input exhausted");
            }
            Some(res) => unsafe { String::from_utf8_unchecked(res) },
        }
    }

    pub fn string_as_string(&mut self) -> String {
        self.read_string()
    }

    pub fn string(&mut self) -> Vec<u8> {
        self.read_string().into_bytes()
    }

    fn read_char(&mut self) -> char {
        self.skip_whitespace();
        self.get().unwrap().into()
    }

    fn read_float(&mut self) -> f64 {
        self.read_string().parse().unwrap()
    }

    pub fn f64(&mut self) -> f64 {
        self.read_float()
    }

    fn refill_buffer(&mut self) -> bool {
        if self.at == self.buf_read {
            self.at = 0;
            self.buf_read = self.input.read(&mut self.buf).unwrap();
            self.buf_read != 0
        } else {
            true
        }
    }

    read_integer_fun!(i32);
    read_integer_fun!(i64);
    read_integer_fun!(i128);
    read_integer_fun!(u32);
    read_integer_fun!(u64);
    read_integer_fun!(usize);
}

pub trait Readable {
    fn read(input: &mut Input) -> Self;
}

impl Readable for String {
    fn read(input: &mut Input) -> Self {
        input.read_string()
    }
}

impl Readable for char {
    fn read(input: &mut Input) -> Self {
        input.read_char()
    }
}

impl Readable for f64 {
    fn read(input: &mut Input) -> Self {
        input.read_string().parse().unwrap()
    }
}

impl Readable for f32 {
    fn read(input: &mut Input) -> Self {
        input.read_string().parse().unwrap()
    }
}

impl<T: Readable> Readable for Vec<T> {
    fn read(input: &mut Input) -> Self {
        let size = input.read();
        input.vec(size)
    }
}

pub struct InputIterator<T: Readable> {
    input: Input,
    phantom: PhantomData<T>,
}

impl<T: Readable> Iterator for InputIterator<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.input.skip_whitespace();
        self.input.peek().map(|_| self.input.read())
    }
}

macro_rules! read_integer {
    ($t:ident) => {
        impl Readable for $t {
            fn read(input: &mut Input) -> Self {
                input.read_integer()
            }
        }
    };
}

read_integer!(i8);
read_integer!(i16);
read_integer!(i32);
read_integer!(i64);
read_integer!(i128);
read_integer!(isize);
read_integer!(u8);
read_integer!(u16);
read_integer!(u32);
read_integer!(u64);
read_integer!(u128);
read_integer!(usize);
}
pub mod output {
use std::io::Write;

pub struct Output {
    output: Box<dyn Write>,
    buf: Vec<u8>,
    at: usize,
    auto_flush: bool,
}

impl Output {
    const DEFAULT_BUF_SIZE: usize = 4096;

    pub fn new(output: Box<dyn Write>) -> Self {
        Self {
            output,
            buf: vec![0; Self::DEFAULT_BUF_SIZE],
            at: 0,
            auto_flush: false,
        }
    }

    pub fn new_stdout() -> Self {
        let stdout = std::io::stdout();
        Self::new(Box::new(stdout))
    }

    pub fn new_file(path: impl AsRef<std::path::Path>) -> Self {
        let file = std::fs::File::create(path).unwrap();
        Self::new(Box::new(file))
    }

    pub fn new_with_auto_flush(output: Box<dyn Write>) -> Self {
        Self {
            output,
            buf: vec![0; Self::DEFAULT_BUF_SIZE],
            at: 0,
            auto_flush: true,
        }
    }

    pub fn flush(&mut self) {
        if self.at != 0 {
            self.output.write_all(&self.buf[..self.at]).unwrap();
            self.at = 0;
            self.output.flush().expect("Couldn't flush output");
        }
    }

    pub fn print<T: Writable>(&mut self, s: T) {
        s.write(self);
    }

    pub fn println<T: Writable>(&mut self, s: T) {
        s.write(self);
        self.put(b'\n');
    }

    pub fn put(&mut self, b: u8) {
        self.buf[self.at] = b;
        self.at += 1;
        if self.at == self.buf.len() {
            self.flush();
        }
    }

    pub fn maybe_flush(&mut self) {
        if self.auto_flush {
            self.flush();
        }
    }

    pub fn print_per_line<T: Writable>(&mut self, arg: &[T]) {
        for i in arg {
            i.write(self);
            self.put(b'\n');
        }
    }

    pub fn print_iter<T: Writable, I: Iterator<Item = T>>(&mut self, iter: I) {
        let mut first = true;
        for e in iter {
            if first {
                first = false;
            } else {
                self.put(b' ');
            }
            e.write(self);
        }
    }

    pub fn print_iter_ref<'a, T: 'a + Writable, I: Iterator<Item = &'a T>>(&mut self, iter: I) {
        let mut first = true;
        for e in iter {
            if first {
                first = false;
            } else {
                self.put(b' ');
            }
            e.write(self);
        }
    }
}

impl Write for Output {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut start = 0usize;
        let mut rem = buf.len();
        while rem > 0 {
            let len = (self.buf.len() - self.at).min(rem);
            self.buf[self.at..self.at + len].copy_from_slice(&buf[start..start + len]);
            self.at += len;
            if self.at == self.buf.len() {
                self.flush();
            }
            start += len;
            rem -= len;
        }
        if self.auto_flush {
            self.flush();
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.flush();
        Ok(())
    }
}

pub trait Writable {
    fn write(&self, output: &mut Output);
}

impl Writable for &str {
    fn write(&self, output: &mut Output) {
        output.write_all(self.as_bytes()).unwrap();
    }
}

impl Writable for String {
    fn write(&self, output: &mut Output) {
        output.write_all(self.as_bytes()).unwrap();
    }
}

impl Writable for char {
    fn write(&self, output: &mut Output) {
        output.put(*self as u8);
    }
}

impl<T: Writable> Writable for [T] {
    fn write(&self, output: &mut Output) {
        output.print_iter_ref(self.iter());
    }
}

impl<T: Writable> Writable for Vec<T> {
    fn write(&self, output: &mut Output) {
        self[..].write(output);
    }
}

macro_rules! write_to_string {
    ($t:ident) => {
        impl Writable for $t {
            fn write(&self, output: &mut Output) {
                self.to_string().write(output);
            }
        }
    };
}

write_to_string!(u8);
write_to_string!(u16);
write_to_string!(u32);
write_to_string!(u64);
write_to_string!(u128);
write_to_string!(usize);
write_to_string!(i8);
write_to_string!(i16);
write_to_string!(i32);
write_to_string!(i64);
write_to_string!(i128);
write_to_string!(isize);
write_to_string!(f32);
write_to_string!(f64);

impl<T: Writable, U: Writable> Writable for (T, U) {
    fn write(&self, output: &mut Output) {
        self.0.write(output);
        output.put(b' ');
        self.1.write(output);
    }
}

impl<T: Writable, U: Writable, V: Writable> Writable for (T, U, V) {
    fn write(&self, output: &mut Output) {
        self.0.write(output);
        output.put(b' ');
        self.1.write(output);
        output.put(b' ');
        self.2.write(output);
    }
}
}
}
pub mod misc {
pub mod dbg_macro {
#[macro_export]

macro_rules! dbg {
    ($first_val:expr, $($val:expr),+ $(,)?) => {
        eprint!("[{}:{}] {} = {:?}",
                    file!(), line!(), stringify!($first_val), &$first_val);
        ($(eprint!(", {} = {:?}", stringify!($val), &$val)),+,);
        eprintln!();
    };
    ($first_val:expr) => {
        eprintln!("[{}:{}] {} = {:?}",
                    file!(), line!(), stringify!($first_val), &$first_val)
    };
}
}
pub mod gen_vector {
pub fn gen_vec<T>(n: usize, f: impl FnMut(usize) -> T) -> Vec<T> {
    (0..n).map(f).collect()
}
}
pub mod num_traits {
use std::cmp::Ordering;
use std::fmt::Debug;
use std::num::Wrapping;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

pub trait HasConstants<T> {
    const MAX: T;
    const MIN: T;
    const ZERO: T;
    const ONE: T;
    const TWO: T;
}

pub trait ConvSimple<T> {
    fn from_i32(val: i32) -> T;
    fn to_i32(self) -> i32;
    fn to_f64(self) -> f64;
    fn to_i128(self) -> i128;
}

pub trait Signum {
    fn signum(&self) -> i32;
}

pub trait Number:
    Copy
    + Clone
    + Default
    + Add<Output = Self>
    + AddAssign
    + Sub<Output = Self>
    + SubAssign
    + Mul<Output = Self>
    + MulAssign
    + Div<Output = Self>
    + DivAssign
    + PartialOrd
    + PartialEq
    + HasConstants<Self>
    + Default
    + Debug
    + Sized
    + ConvSimple<Self>
{
}

/// Ordered floating-point arithmetic used by geometry algorithms.
/// Implementations must retain their own precision in arithmetic and square roots.
/// As with `OrdF64`, ordering assumes operands are not NaN.
pub trait Double: Number + Ord + Neg<Output = Self> + From<f64> + From<i64> {
    const EPS: Self;
    /// Tolerance for checking computed intersections in debug assertions.
    const SMALL_EPS: Self = Self::EPS;

    fn abs(self) -> Self;
    fn sqrt(self) -> Self;
    fn is_finite(self) -> bool;

    /// Accepts either absolute error or relative error against the smaller magnitude.
    /// NaN never compares equal; infinities compare equal only to themselves.
    fn eq_with_eps(&self, other: &Self, eps: Self) -> bool {
        if !self.is_finite() || !other.is_finite() {
            return self == other;
        }
        let abs_diff = (*self - *other).abs();
        abs_diff <= eps || abs_diff <= self.abs().min(other.abs()) * eps
    }

    fn eq_with_default_eps(&self, other: &Self) -> bool {
        self.eq_with_eps(other, Self::EPS)
    }
}

impl<
        T: Copy
            + Add<Output = Self>
            + AddAssign
            + Sub<Output = Self>
            + SubAssign
            + Mul<Output = Self>
            + MulAssign
            + Div<Output = Self>
            + DivAssign
            + PartialOrd
            + PartialEq
            + HasConstants<Self>
            + Default
            + Debug
            + Sized
            + ConvSimple<Self>,
    > Number for T
{
}

macro_rules! has_constants_impl {
    ($t: ident) => {
        impl HasConstants<$t> for $t {
            const MAX: $t = $t::MAX;
            const MIN: $t = $t::MIN;
            const ZERO: $t = 0;
            const ONE: $t = 1;
            const TWO: $t = 2;
        }

        impl ConvSimple<$t> for $t {
            fn from_i32(val: i32) -> $t {
                val as $t
            }

            fn to_i32(self) -> i32 {
                self as i32
            }

            fn to_f64(self) -> f64 {
                self as f64
            }

            fn to_i128(self) -> i128 {
                self as i128
            }
        }
    };
}

has_constants_impl!(i32);
has_constants_impl!(i64);
has_constants_impl!(i128);
has_constants_impl!(u32);
has_constants_impl!(u64);
has_constants_impl!(u128);
has_constants_impl!(usize);
has_constants_impl!(u8);

impl<T: HasConstants<T>> HasConstants<Self> for Wrapping<T> {
    const MAX: Self = Wrapping(T::MAX);
    const MIN: Self = Wrapping(T::MIN);
    const ZERO: Self = Wrapping(T::ZERO);
    const ONE: Self = Wrapping(T::ONE);
    const TWO: Self = Wrapping(T::TWO);
}

impl<T: ConvSimple<T>> ConvSimple<Self> for Wrapping<T> {
    fn from_i32(val: i32) -> Self {
        Wrapping(T::from_i32(val))
    }

    fn to_i32(self) -> i32 {
        self.0.to_i32()
    }

    fn to_f64(self) -> f64 {
        self.0.to_f64()
    }

    fn to_i128(self) -> i128 {
        self.0.to_i128()
    }
}

impl ConvSimple<Self> for f64 {
    fn from_i32(val: i32) -> Self {
        val as f64
    }

    fn to_i32(self) -> i32 {
        self as i32
    }

    fn to_f64(self) -> f64 {
        self
    }

    fn to_i128(self) -> i128 {
        self as i128
    }
}

impl HasConstants<Self> for f64 {
    const MAX: Self = Self::MAX;
    const MIN: Self = -Self::MAX;
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
}

impl<T: Number + Ord> Signum for T {
    fn signum(&self) -> i32 {
        match self.cmp(&T::ZERO) {
            Ordering::Greater => 1,
            Ordering::Less => -1,
            Ordering::Equal => 0,
        }
    }
}
}
pub mod rand {
use crate::algo_lib::misc::gen_vector::gen_vec;
use crate::algo_lib::misc::num_traits::Number;
use std::ops::Range;
use std::time::{SystemTime, UNIX_EPOCH};


pub struct Random {
    state: u64,
}

impl Random {
    pub fn gen_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    #[allow(dead_code)]
    pub fn next_in_range(&mut self, from: usize, to: usize) -> usize {
        assert!(from < to);
        (from as u64 + self.gen_u64() % ((to - from) as u64)) as usize
    }

    pub fn gen_index<T>(&mut self, a: &[T]) -> usize {
        self.gen_range(0..a.len())
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub fn gen_double(&mut self) -> f64 {
        (self.gen_u64() as f64) / (usize::MAX as f64)
    }

    #[allow(dead_code)]
    pub fn new(seed: u64) -> Self {
        let state = if seed == 0 { 787788 } else { seed };
        Self { state }
    }

    pub fn new_time_seed() -> Self {
        let time = SystemTime::now();
        let seed = (time.duration_since(UNIX_EPOCH).unwrap().as_nanos() % 1_000_000_000) as u64;
        if seed == 0 {
            Self::new(787788)
        } else {
            Self::new(seed)
        }
    }

    #[allow(dead_code)]
    pub fn gen_permutation(&mut self, n: usize) -> Vec<usize> {
        let mut result: Vec<_> = (0..n).collect();
        for i in 0..n {
            let idx = self.next_in_range(0, i + 1);
            result.swap(i, idx);
        }
        result
    }

    pub fn shuffle<T>(&mut self, a: &mut [T]) {
        for i in 1..a.len() {
            a.swap(i, self.gen_range(0..i + 1));
        }
    }

    pub fn gen_range<T>(&mut self, range: Range<T>) -> T
    where
        T: Number,
    {
        let from = T::to_i32(range.start);
        let to = T::to_i32(range.end);
        assert!(from < to);
        let len = (to - from) as usize;
        T::from_i32(self.next_in_range(0, len) as i32 + from)
    }

    pub fn gen_vec<T>(&mut self, n: usize, range: Range<T>) -> Vec<T>
    where
        T: Number,
    {
        gen_vec(n, |_| self.gen_range(range.clone()))
    }

    pub fn gen_nonempty_range(&mut self, n: usize) -> Range<usize> {
        let x = self.gen_range(0..n);
        let y = self.gen_range(0..n);
        if x <= y {
            x..y + 1
        } else {
            y..x + 1
        }
    }

    pub fn gen_bool(&mut self) -> bool {
        self.gen_range(0..2) == 0
    }
}
}
}
}
