//! 除法之外的表达式按拓扑顺序存放。每个根以其实际非负分支定义。
mod node;
mod rational;
mod sign;
mod copy;

use super::{range::Range, work::Work};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;
use node::Node;
use rational::order;
pub(super) use node::{Binary, Id, Kind};
pub(super) use rational::read_parts;

/// 节点与幅值索引只在本对象的活动前缀内有效。零、一始终占用 0、1。
pub(super) struct Arena<'l, 'c> {
    nodes: Work<'l, Node>,
    words: Work<'l, u32>,
    pub(super) ledger: &'l ResourceLedger,
    pub(super) cancel: CancellationToken<'c>,
}

impl<'l, 'c> Arena<'l, 'c> {
    pub(super) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let mut arena = Self { nodes: Work::new(ledger)?, words: Work::new(ledger)?, ledger, cancel };
        arena.write_rational(RationalInputLimbs { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] })?;
        arena.write_rational(RationalInputLimbs { sign: IntegerSign::Positive, numerator: &[1], denominator: &[1] })?;
        Ok(arena)
    }

    pub(super) fn mark(&self) -> [usize; 2] { [self.nodes.len(), self.words.len()] }

    pub(super) fn trim(&mut self, [nodes, words]: [usize; 2]) {
        self.nodes.trim(nodes);
        self.words.trim(words);
        // 分裂缓存可以包含已退回的派生节点。符号只描述原真值，仍有效。
        for node in self.nodes.slice_mut() { node.split = None; }
    }

    fn node(&self, id: Id) -> Node { self.nodes.slice()[id as usize] }

    pub(super) fn range(&self, id: Id) -> Option<Range> { self.node(id).range }

    pub(super) fn integer(&mut self, n: i128) -> Result<Id> {
        self.integer_parts(n.unsigned_abs(), if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive })
    }

    pub(super) fn integer_parts(&mut self, magnitude: u128, mut sign: IntegerSign) -> Result<Id> {
        let limbs = core::array::from_fn::<_, 4, _>(|i| (magnitude >> (32 * i)) as u32);
        let n = limbs.iter().rposition(|&w| w != 0).map_or(0, |i| i + 1);
        if n == 0 { sign = IntegerSign::Zero; }
        self.rational(RationalInputLimbs { sign, numerator: &limbs[..n], denominator: &[1] })
    }

    pub(super) fn rational(&mut self, value: RationalInputLimbs<'_>) -> Result<Id> {
        observe(self.cancel)?;
        if matches!(value.sign, IntegerSign::Zero) { return Ok(0); }
        if matches!(value.sign, IntegerSign::Positive) && value.numerator == [1] && value.denominator == [1] {
            return Ok(1);
        }
        self.write_rational(value)
    }

    fn write_rational(&mut self, value: RationalInputLimbs<'_>) -> Result<Id> {
        let start = word(self.words.len())?;
        let [n, d] = [word(value.numerator.len())?, word(value.denominator.len())?];
        let sign = match value.sign { IntegerSign::Zero => 0, IntegerSign::Positive => 1, IntegerSign::Negative => 2 };
        self.words.extend(&[sign, n, d], self.cancel)?;
        self.words.extend(value.numerator, self.cancel)?;
        self.words.extend(value.denominator, self.cancel)?;
        self.push(Kind::Rational { start, length: word(self.words.len())? - start },
            if start == 0 { Some(Range::ZERO) } else if start == 4 { Some(Range::ONE) } else { Range::rational(value) }, None, Some(order(value.sign)))
    }

    pub(super) fn add(&mut self, a: Id, b: Id) -> Result<Id> { self.binary(Binary::Add, a, b) }
    pub(super) fn sub(&mut self, a: Id, b: Id) -> Result<Id> { self.binary(Binary::Sub, a, b) }
    pub(super) fn mul(&mut self, a: Id, b: Id) -> Result<Id> { self.binary(Binary::Mul, a, b) }

    pub(super) fn binary(&mut self, op: Binary, a: Id, b: Id) -> Result<Id> {
        observe(self.cancel)?;
        match op {
            Binary::Add if a == 0 => return Ok(b),
            Binary::Add | Binary::Sub if b == 0 => return Ok(a),
            Binary::Sub if a == b => return Ok(0),
            Binary::Mul if a == 0 || b == 0 => return Ok(0),
            Binary::Mul if a == 1 => return Ok(b),
            Binary::Mul if b == 1 => return Ok(a),
            _ => (),
        }
        let [left, right] = [self.node(a), self.node(b)];
        if matches!(op, Binary::Mul) && a == b
            && let Kind::Sqrt(r) = left.kind { return Ok(r); }
        if matches!(left.kind, Kind::Rational { .. }) && matches!(right.kind, Kind::Rational { .. }) {
            return self.rational_binary(op, a, b);
        }
        let range = left.range.zip(right.range).and_then(|(a, b)| match op {
            Binary::Add => a.add(b), Binary::Sub => a.sub(b), Binary::Mul => a.mul(b),
        });
        self.push(Kind::Binary(op, a, b), range, left.top.max(right.top), None)
    }

    /// @pre 根内数已经精确判为非负或由有证几何公式保证非负。
    pub(super) fn sqrt(&mut self, radicand: Id) -> Result<Id> {
        observe(self.cancel)?;
        if radicand <= 1 { return Ok(radicand); }
        let source = self.node(radicand);
        let rational = matches!(source.kind, Kind::Rational { .. });
        for (i, node) in self.nodes.slice().iter().enumerate() {
            if i % 256 == 0 { observe(self.cancel)?; }
            if let Kind::Sqrt(r) = node.kind
                && (r == radicand || rational && self.same_rational(r, radicand)?) { return word(i); }
        }
        if rational && let Some(root) = self.rational_sqrt(radicand)? { return Ok(root); }
        let next = word(self.nodes.len())?;
        let range = source.range.and_then(Range::sqrt);
        self.push(Kind::Sqrt(radicand), range, Some(next), None)
    }

    fn same_rational(&self, a: Id, b: Id) -> Result<bool> {
        if !matches!(self.node(a).kind, Kind::Rational { .. }) { return Ok(false); }
        let [a, b] = [self.rational_parts(a)?, self.rational_parts(b)?];
        if order(a.sign) != order(b.sign) { return Ok(false); }
        for (a, b) in [(a.numerator, b.numerator), (a.denominator, b.denominator)] {
            if a.len() != b.len() { return Ok(false); }
            for (x, y) in a.chunks(256).zip(b.chunks(256)) {
                observe(self.cancel)?;
                if x != y { return Ok(false); }
            }
        }
        Ok(true)
    }

    fn push(&mut self, kind: Kind, range: Option<Range>, top: Option<Id>, sign: Option<Ordering>) -> Result<Id> {
        let id = word(self.nodes.len())?;
        require(kind.children().into_iter().flatten().all(|child| child < id))?;
        self.nodes.push(Node { kind, range, top, split: None, sign }, self.cancel)?;
        Ok(id)
    }
}

pub(in crate::algebraic::general::metric) fn word(value: usize) -> Result<u32> {
    u32::try_from(value).map_err(|_| capacity_error())
}
