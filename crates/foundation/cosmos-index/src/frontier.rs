use core::marker::PhantomData;
use cosmos_foundation::{Error, Result};
use cosmos_memory::{Lifo, LoanBuffer};
use crate::{Domain, Position};

/// 具体域和用途的固定LIFO；不导出可写raw条目，无增长、任务完成或覆盖结论。
/// 标记与安排的组合原子性属于后继算法；Rust借用控制独占工作存储。
pub struct Frontier<'d, 's, K, P> {
    domain: &'d Domain<K>,
    lifo: Lifo<'s>,
    purpose: PhantomData<fn(P) -> P>,
}

impl<'d, 's, K, P> Frontier<'d, 's, K, P> {
    /// 清空旧条目后绑定具体域；失败归还原loan，O(1)，无申请/释放。
    pub fn prepare(domain: &'d Domain<K>, loan: LoanBuffer<'s, u64>) -> core::result::Result<Self, (Error, LoanBuffer<'s, u64>)> {
        Lifo::prepare(loan).map(|lifo| Self { domain, lifo, purpose: PhantomData })
    }
    /// 当前待取数，O(1)，不包含已弹出的活动项。
    pub fn len(&self) -> usize { self.lifo.len() }
    /// 完整容量，O(1)。
    pub fn capacity(&self) -> usize { self.lifo.capacity() }
    /// 当前无待取条目，O(1)，不表示遍历完成。
    pub fn is_empty(&self) -> bool { self.lifo.is_empty() }
    /// 剩余容量，O(1)。
    pub fn remaining(&self) -> usize { self.lifo.remaining() }
    /// 先核同源/范围再写raw位置；错域优先于满表，失败保持，O(1)。
    pub fn push(&mut self, position: Position<'_, K>) -> Result<()> { self.lifo.push(self.domain.resolve(position)?) }
    /// 转交末项并重新受检还原Position；寿命只借域，不借前沿，O(1)。
    /// 空为None，不代表已取活动项处理完成；错误保持现有分类。
    pub fn pop(&mut self) -> Result<Option<Position<'d, K>>> {
        match self.lifo.pop()? {
            Some(index) => Ok(Some(self.domain.position(index)?)),
            None => Ok(None),
        }
    }
    /// 放弃待取项，不释放/扣账，不形成成功或完整阴性，O(1)。
    pub fn abandon(&mut self) -> Result<()> { self.lifo.abandon() }
}
