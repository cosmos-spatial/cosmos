//! 候选比较和见证绑定。两份受账 DAG 分别保存当前叶和现任最优。
use super::{AlgebraicDistanceSource, arena::{Arena, Id}, candidate,
    feature::{self, Point}, scalar::Scalar, storage};
use crate::error::{rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{PreparedResult, ResourceLedger};
use core::cmp::Ordering::{Equal, Greater, Less};

#[derive(Clone, Copy)]
pub(super) enum Witness {
    Features([usize; 2]),
    Contained { source: usize, feature: usize },
}

#[derive(Clone, Copy)]
pub(super) struct Pair {
    squared: Scalar,
    points: [Point; 2],
    witness: Witness,
    zero: bool,
}

impl Pair {
    fn ids(self) -> [Id; storage::ROOTS] {
        let [[x, y], [u, v]] = self.points;
        let [p, q] = self.squared.0;
        let [a, b] = x.0;
        let [c, d] = y.0;
        let [e, f] = u.0;
        let [g, h] = v.0;
        [p, q, a, b, c, d, e, f, g, h]
    }

    fn remapped(self, [p, q, a, b, c, d, e, f, g, h]: [Id; storage::ROOTS]) -> Self {
        Self { squared: Scalar([p, q]), points: [[Scalar([a, b]), Scalar([c, d])], [Scalar([e, f]), Scalar([g, h])]], ..self }
    }
}

pub(super) struct Search<'l, 'c> {
    pub(super) scratch: Arena<'l, 'c>,
    best: Arena<'l, 'c>,
    base: [usize; 2],
    pair: Option<Pair>,
    pub(super) witness: Witness,
}

impl<'l, 'c> Search<'l, 'c> {
    pub(super) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let scratch = Arena::new(ledger, cancel)?;
        let base = scratch.mark();
        Ok(Self { scratch, best: Arena::new(ledger, cancel)?, base, pair: None, witness: Witness::Features([0; 2]) })
    }

    pub(super) fn reset(&mut self) { self.scratch.trim(self.base); }

    /// 独立量测下一对特征时不能保留上一对的最优值。两份区的常量前缀相同。
    pub(super) fn clear_pair(&mut self) {
        self.reset();
        self.pair = None;
        self.best.trim(self.base);
    }

    /// 仅在当前最优值所属的区内比较阈值。下次替换或 clear_pair 后不再引用。
    pub(super) fn best_squared(&mut self) -> Result<(&mut Arena<'l,'c>,Scalar)> {
        let squared = self.pair.ok_or_else(rejected)?.squared;
        Ok((&mut self.best,squared))
    }

    pub(super) fn zero(&self) -> bool { self.pair.is_some_and(|pair| pair.zero) }

    pub(super) fn common(&mut self, point: Point) -> Result<()> {
        self.replace(Pair { squared: Scalar::ZERO, points: [point; 2], witness: self.witness, zero: true })
    }

    pub(super) fn offer(&mut self, points: [Point; 2]) -> Result<()> {
        let squared = feature::distance(&mut self.scratch, points[0], points[1])?;
        self.offer_squared(points, squared)
    }

    pub(super) fn offer_squared(&mut self, points: [Point; 2], squared: Scalar) -> Result<()> {
        if self.zero() { return Ok(()); }
        let w = &mut self.scratch;
        if let Some(best) = self.pair {
            let simple = squared.range(w).zip(best.squared.range(&self.best)).and_then(|(a, b)| a.compare(b));
            let order = match simple {
                Some(order) => order,
                None => {
                    let mark = w.mark();
                    let other = Scalar(w.copy_from(&self.best, best.squared.0)?);
                    let order = squared.compare(w, other)?;
                    w.trim(mark);
                    order
                }
            };
            if order != Less { return Ok(()); }
        }
        let order = squared.sign(w)?;
        require(order != Less)?;
        self.replace(Pair { squared, points, witness: self.witness, zero: order == Equal })
    }

    fn replace(&mut self, pair: Pair) -> Result<()> {
        self.best.trim(self.base);
        let ids = self.best.copy_from(&self.scratch, pair.ids())?;
        self.pair = Some(pair.remapped(ids));
        Ok(())
    }

    /// 两个已核点的外包最大差给出实际见证距离的上界。宽度不足时停止尝试筛退。
    pub(super) fn upper(&self) -> Option<u128> {
        let [a, b] = self.pair?.points;
        (0..2).try_fold(0u128, |total, i| {
            let [lo, hi] = a[i].range(&self.best)?.fixed()?;
            let [from, to] = b[i].range(&self.best)?.fixed()?;
            let d = (i128::from(lo) - i128::from(to)).unsigned_abs()
                .max((i128::from(hi) - i128::from(from)).unsigned_abs());
            total.checked_add(d.checked_mul(d)?)
        })
    }

    /// @brief 从实际两侧载荷重新读取见证片，核对点的载体关联、闭范围和两点平方差。
    /// 包含分支的公共点先通过精确绕数，随后核对其在另一份输入的实际来源。
    pub(super) fn verify(&mut self, inputs: [AlgebraicDistanceSource<'_>; 2]) -> Result<()> {
        self.reset();
        let w = &mut self.scratch;
        let pair = self.pair.ok_or_else(rejected)?;
        let pair = pair.remapped(w.copy_from(&self.best, pair.ids())?);
        let [p, q] = pair.points;
        let squared = feature::distance(w, p, q)?;
        require(squared.compare(w, pair.squared)? == Equal)?;
        match pair.witness {
            Witness::Features(ids) => {
                for i in 0..2 {
                    let actual = inputs[i].read(ids[i], w)?;
                    require(candidate::incident(w, actual, pair.points[i])?)?;
                }
            }
            Witness::Contained { source, feature } => {
                let actual = inputs[source].read(feature, w)?;
                require(pair.zero && candidate::incident(w, actual, pair.points[source])?)?;
            }
        }
        require(pair.squared.sign(w)? == if pair.zero { Equal } else { Greater })
    }

    pub(super) fn finish(self) -> Result<PreparedResult<'l, u32>> {
        let pair = self.pair.ok_or_else(rejected)?;
        storage::prepare(&self.best, pair.ids(), self.scratch.ledger, self.scratch.cancel)
    }
}
