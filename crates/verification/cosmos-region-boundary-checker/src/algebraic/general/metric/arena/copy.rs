//! 只重新连接目标标量可达的表达式及有理幅值，废弃根和比较归约结果均不进入冻结载荷。
use super::{Arena, Id, Kind, word};
use crate::error::observe;
use cosmos_foundation::Result;

impl Arena<'_, '_> {
    pub(in crate::algebraic::general::metric) fn copy_from<const N: usize>(&mut self, source: &Arena<'_, '_>, ids: [Id; N]) -> Result<[Id; N]> {
        let marks = super::super::super::buffer::filled(self.ledger, source.nodes.len(), None, self.cancel)?;
        self.copy_with(source, ids, marks)
    }

    fn copy_with<const N: usize>(
        &mut self, source: &Arena<'_, '_>, ids: [Id; N], mut marks: cosmos_runtime::BudgetedScratch<'_, Option<Id>>,
    ) -> Result<[Id; N]> {
        let marks = marks.as_mut_slice();
        for id in ids { marks[id as usize] = Some(0); }
        let last = ids.into_iter().max().unwrap_or(0) as usize;
        for i in (0..=last).rev() {
            observe(self.cancel)?;
            if marks[i].is_none() { continue; }
            for child in source.nodes.slice()[i].kind.children().into_iter().flatten() {
                marks[child as usize] = Some(0);
            }
        }
        for i in 0..=last {
            observe(self.cancel)?;
            if marks[i].is_none() { continue; }
            let translate = |id: Id| marks[id as usize].expect("已依拓扑顺序重连子式");
            let old = source.nodes.slice()[i];
            let new = match old.kind {
                Kind::Rational { .. } => self.rational(source.rational_parts(word(i)?)?)?,
                Kind::Binary(op, a, b) => {
                    let [a, b] = [a, b].map(translate);
                    let top = self.node(a).top.max(self.node(b).top);
                    self.push(Kind::Binary(op, a, b), old.range, top, old.sign)?
                }
                Kind::Sqrt(r) => self.copy_root(translate(r), old)?,
            };
            marks[i] = Some(new);
        }
        Ok(ids.map(|id| marks[id as usize].expect("所有标量已标记")))
    }

    fn copy_root(&mut self, r: Id, old: super::Node) -> Result<Id> {
        let rational = matches!(self.node(r).kind, Kind::Rational { .. });
        for (i, node) in self.nodes.slice().iter().enumerate() {
            if i % 256 == 0 { observe(self.cancel)?; }
            if let Kind::Sqrt(existing) = node.kind
                && (existing == r || rational && self.same_rational(existing, r)?) { return word(i); }
        }
        let next = word(self.nodes.len())?;
        self.push(Kind::Sqrt(r), old.range, Some(next), old.sign)
    }

    pub(in crate::algebraic::general::metric) fn kinds(&self) -> impl DoubleEndedIterator<Item = Kind> + ExactSizeIterator + '_ { self.nodes.slice().iter().map(|node| node.kind) }
    pub(in crate::algebraic::general::metric) fn words(&self) -> &[u32] { self.words.slice() }
}
