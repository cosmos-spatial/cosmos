//! 同一表达式的最高根只展开一次。所有可变深度控制均进入同一受控工作集。
use super::{Arena, Binary, Id, Kind};
use crate::error::{observe, rejected, require};
use cosmos_foundation::Result;
use core::cmp::Ordering::{self, Equal, Greater, Less};

#[derive(Clone, Copy)]
enum Task {
    Sign(Id),
    Terms { value: Id, a: Id, b: Id, radicand: Id },
    Combine { value: Id, sign: Ordering, residual: Id },
}

impl Arena<'_, '_> {
    /// @brief 判定由有理数和有限主平方根塔表达的真值符号。
    /// @pre 所有根内值非负，根内所依赖的根严格早于自身。
    /// @post 重合或相依根产生真零。异号仅比较去掉最高根后的 A²−B²r。
    /// @complexity K 为实际生成的分裂与归约 DAG 节点，除有理幅值运算外用 O(K) 活跃辅助存储；
    /// 最高根层数 R 增大时，极端分支及系数增长可达指数级，实际均受账目限制。
    pub(in crate::algebraic::general::metric) fn sign(&mut self, value: Id) -> Result<Ordering> {
        observe(self.cancel)?;
        if let Some(sign) = self.known(value) { return Ok(sign); }
        let mark = self.mark();
        let result = self.reduce_sign(value);
        self.trim(mark);
        result
    }

    fn known(&self, value: Id) -> Option<Ordering> {
        let node = self.node(value);
        node.sign.or_else(|| node.range?.compare(super::Range::ZERO))
    }

    fn record_sign(&mut self, value: Id, sign: Ordering) { self.nodes.slice_mut()[value as usize].sign = Some(sign); }

    fn reduce_sign(&mut self, value: Id) -> Result<Ordering> {
        let mut pending = super::super::work::Work::new(self.ledger)?;
        let mut split_pending = super::super::work::Work::new(self.ledger)?;
        pending.push(Task::Sign(value), self.cancel)?;
        while let Some(task) = pending.pop() {
            observe(self.cancel)?;
            match task {
                Task::Sign(value) => {
                    if self.known(value).is_some() { continue; }
                    let top = self.node(value).top.ok_or_else(rejected)?;
                    let Kind::Sqrt(radicand) = self.node(top).kind else { return Err(rejected()); };
                    let [a, b] = self.split(value, top, radicand, &mut split_pending)?;
                    pending.push(Task::Terms { value, a, b, radicand }, self.cancel)?;
                    for item in [radicand, a, b] {
                        if self.known(item).is_none() { pending.push(Task::Sign(item), self.cancel)?; }
                    }
                }
                Task::Terms { value, a, b, radicand } => {
                    let [ax, bx, rx] = [a, b, radicand].map(|item| self.known(item).expect("子式符号已就绪"));
                    require(rx != Less)?;
                    if rx == Equal || bx == Equal { self.record_sign(value, ax); }
                    else if ax == Equal || ax == bx { self.record_sign(value, bx); }
                    else {
                        let aa = self.mul(a, a)?;
                        let bb = self.mul(b, b)?;
                        let bbr = self.mul(bb, radicand)?;
                        let residual = self.sub(aa, bbr)?;
                        pending.push(Task::Combine { value, sign: ax, residual }, self.cancel)?;
                        if self.known(residual).is_none() { pending.push(Task::Sign(residual), self.cancel)?; }
                    }
                }
                Task::Combine { value, sign, residual } => {
                    let residual = self.known(residual).ok_or_else(rejected)?;
                    self.record_sign(value, if sign == Greater { residual } else { residual.reverse() });
                }
            }
        }
        self.known(value).ok_or_else(rejected)
    }

    fn separated(&self, id: Id, top: Id) -> Option<[Id; 2]> {
        if id == top { return Some([0, 1]); }
        let node = self.node(id);
        if node.top < Some(top) { Some([id, 0]) } else { node.split }
    }

    fn split(
        &mut self, value: Id, top: Id, radicand: Id,
        pending: &mut super::super::work::Work<'_, (Id, bool)>,
    ) -> Result<[Id; 2]> {
        pending.push((value, false), self.cancel)?;
        while let Some((id, children_ready)) = pending.pop() {
            observe(self.cancel)?;
            if self.separated(id, top).is_some() { continue; }
            let Kind::Binary(op, a, b) = self.node(id).kind else { return Err(rejected()); };
            if !children_ready {
                pending.push((id, true), self.cancel)?;
                for child in [b, a] {
                    if self.separated(child, top).is_none() { pending.push((child, false), self.cancel)?; }
                }
                continue;
            }
            let [a, b] = [a, b].map(|child| self.separated(child, top).expect("子式系数已就绪"));
            let split = match op {
                Binary::Mul => {
                    // (a₀+a₁t)(b₀+b₁t)，仅在偶次项用 t²=r。
                    let even = self.mul(a[0], b[0])?;
                    let odd = self.mul(a[1], b[1])?;
                    let odd = self.mul(odd, radicand)?;
                    let ab = self.mul(a[0], b[1])?;
                    let ba = self.mul(a[1], b[0])?;
                    [self.add(even, odd)?, self.add(ab, ba)?]
                }
                op => [self.binary(op, a[0], b[0])?, self.binary(op, a[1], b[1])?],
            };
            self.nodes.slice_mut()[id as usize].split = Some(split);
        }
        self.separated(value, top).ok_or_else(rejected)
    }
}
