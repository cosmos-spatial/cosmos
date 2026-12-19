//! 一份自持的冻结目录。条件和关系按声明顺序解码，不依赖枚举内存布局。
use super::{SceneRequirement as Test, SceneRule, evaluate::Row};
use crate::{RegionPointLocation as P, RegionRelation, error::{capacity_error, rejected, require}};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_region_boundary::RegionIntersectionDimension as D;

pub(super) const HEADER: usize = 8;
pub(super) const RULE: usize = 5;
pub(super) const PAIR: usize = 9;

pub(super) fn split(n: u64) -> [u32; 2] { [n as u32, (n >> 32) as u32] }
fn value(a: u32, b: u32) -> u64 { u64::from(a) | (u64::from(b) << 32) }

pub(super) fn rule_words(rule: SceneRule) -> [u32; RULE] {
    let [i, j] = rule.pair.unwrap_or([u32::MAX; 2]);
    let (code, nm) = match rule.requirement {
        Test::Clearance(v) => (0, v),
        Test::Disjoint => (1, 0),
        Test::NoCommonInterior => (2, 0),
        Test::Covers(v) => (3, v),
        Test::ContainsInInterior => (4, 0),
    };
    let [lo, hi] = split(nm);
    [i, j, code, lo, hi]
}

pub(super) fn pair_words(row: Row) -> [u32; PAIR] {
    let [a, b] = row.pair;
    let [start, end] = row.hits;
    let [p, q, r] = row.proof;
    let order = match row.order { None => 0, Some(Less) => 1, Some(Equal) => 2, Some(Greater) => 3 };
    let mut matrix = 0;
    let axes = [P::Interior, P::Boundary, P::Exterior];
    for i in axes.into_iter().rev() {
        for j in axes.into_iter().rev() {
            matrix = matrix * 4 + match row.matrix.dimension(i, j) {
                D::Empty => 0, D::Point => 1, D::Curve => 2, D::Area => 3,
            };
        }
    }
    [a, b, matrix, order, start, end, p, q, r]
}

#[derive(Clone, Copy)]
pub(super) struct Image<'a> {
    pub(super) objects: usize,
    pub(super) rules: usize,
    pub(super) pairs: usize,
    pub(super) candidates: u64,
    pub(super) radius: u64,
    pub(super) hits: &'a [u32],
    pub(super) data: &'a [u32],
    ids: &'a [u32],
    tests: &'a [u32],
    offsets: &'a [u32],
    incident: &'a [u32],
    rows: &'a [u32],
}

fn take<'a>(input: &mut &'a [u32], n: usize, stride: usize) -> Result<&'a [u32]> {
    let len = n.checked_mul(stride).ok_or_else(capacity_error)?;
    let (block, rest) = input.split_at_checked(len).ok_or_else(rejected)?;
    *input = rest;
    Ok(block)
}

impl<'a> Image<'a> {
    pub(super) fn read(words: &'a [u32]) -> Result<Self> {
        let (&[n, q, k, c, a, b, lo, hi], mut rest) = words.split_first_chunk::<HEADER>().ok_or_else(rejected)?;
        let (objects, rules, pairs) = (n as usize, q as usize, k as usize);
        let ids = take(&mut rest, objects, 2)?;
        let tests = take(&mut rest, rules, RULE)?;
        let offsets = take(&mut rest, objects.checked_add(1).ok_or_else(capacity_error)?, 1)?;
        let incident = take(&mut rest, pairs, 2)?;
        require(offsets[0] == 0 && offsets[objects] as usize == incident.len())?;
        let rows = take(&mut rest, pairs, PAIR)?;
        let hits = take(&mut rest, c as usize, 1)?;
        Ok(Self {
            objects, rules, pairs, candidates: value(a, b), radius: value(lo, hi),
            ids, tests, offsets, incident, rows, hits, data: rest,
        })
    }

    pub(super) fn id(self, i: usize) -> Option<u64> {
        if i >= self.objects { return None; }
        Some(value(self.ids[2*i], self.ids[2*i+1]))
    }

    pub(super) fn rule(self, i: usize) -> Option<SceneRule> {
        if i >= self.rules { return None; }
        let &[left, right, kind, a, b] = self.tests[RULE*i..].first_chunk::<RULE>()?;
        let pair = ([left, right] != [u32::MAX; 2]).then_some([left, right]);
        let requirement = match (kind, value(a, b)) {
            (0, n) => Test::Clearance(n), (1, 0) => Test::Disjoint,
            (2, 0) => Test::NoCommonInterior, (3, n) => Test::Covers(n),
            (4, 0) => Test::ContainsInInterior, _ => return None,
        };
        Some(SceneRule { pair, requirement })
    }

    pub(super) fn incident(self, i: usize) -> Option<&'a [u32]> {
        if i >= self.objects { return None; }
        self.incident.get(self.offsets[i] as usize..self.offsets[i + 1] as usize)
    }

    pub(super) fn row(self, i: usize) -> Option<Row> {
        if i >= self.pairs { return None; }
        let &[a, b, grid, code, start, end, x, y, z] = self.rows[i*PAIR..].first_chunk::<PAIR>()?;
        if grid >> 18 != 0 { return None; }
        let cells = core::array::from_fn(|i| core::array::from_fn(|j| {
            [D::Empty, D::Point, D::Curve, D::Area][((grid >> (6*i + 2*j)) & 3) as usize]
        }));
        let order = *[None, Some(Less), Some(Equal), Some(Greater)].get(code as usize)?;
        Some(Row { pair: [a, b], matrix: RegionRelation::from_cells(cells), order,
            hits: [start, end], proof: [x, y, z] })
    }
}
