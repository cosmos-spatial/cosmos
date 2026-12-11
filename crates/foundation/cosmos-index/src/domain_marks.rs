use core::marker::PhantomData;
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_memory::{Bitmap, Dirty, LoanBuffer, MarkOutcome, Ready};
use crate::{Domain, Position};

/// 私有完整域位图；位数始终等于domain.len，P区分工作用途而非生命周期授权。
/// 无restart、域重绑或可写底层位图导出；换域须结束包装并重借owner。
pub struct DomainMarks<'d, 's, K, P, State> {
    domain: &'d Domain<K>,
    bitmap: Bitmap<'s, State>,
    purpose: PhantomData<fn(P) -> P>,
}

impl<'d, 's, K, P> DomainMarks<'d, 's, K, P, Dirty> {
    /// 唯一工厂以完整domain.len准备Dirty；失败返原loan且前缀和值保持。
    /// O(1)，不申请；同长外来切片仅提供工作存储，不成为实体旁列证明。
    pub fn prepare(domain: &'d Domain<K>, loan: LoanBuffer<'s, u8>) -> core::result::Result<Self, (Error, LoanBuffer<'s, u8>)> {
        Bitmap::prepare(loan, domain.len()).map(|bitmap| Self { domain, bitmap, purpose: PhantomData })
    }
}

impl<'d, 's, K, P, State> DomainMarks<'d, 's, K, P, State> {
    /// 完整本轮清零后Ready；失败保留同一domain/P并归还Dirty。
    /// O(ceil(domain.len/8))时间、O(1)空间，无申请/回调，取消不变成功。
    pub fn reset(self, cancel: CancellationToken<'_>) -> core::result::Result<DomainMarks<'d, 's, K, P, Ready>, (Error, DomainMarks<'d, 's, K, P, Dirty>)> {
        match self.bitmap.reset(cancel) {
            Ok(bitmap) => Ok(DomainMarks { domain: self.domain, bitmap, purpose: PhantomData }),
            Err((error, bitmap)) => Err((error, DomainMarks { domain: self.domain, bitmap, purpose: PhantomData })),
        }
    }
}

impl<K, P> DomainMarks<'_, '_, K, P, Ready> {
    /// 先核位置同源和范围，再读位；错域ContractMismatch，O(1)，无申请。
    pub fn test(&self, position: Position<'_, K>) -> Result<bool> { self.bitmap.test(self.domain.resolve(position)?) }
    /// 先核位置同源和范围，再只置该位；失败保持，O(1)，无申请/共享写。
    pub fn mark(&mut self, position: Position<'_, K>) -> Result<MarkOutcome> { self.bitmap.mark(self.domain.resolve(position)?) }
    /// 完整有效位覆盖谓词；取消保持Ready和标记，O(ceil(domain.len/8))。
    /// 不证明来源已完整扫描或结构/几何正确。
    pub fn all_marked(&self, cancel: CancellationToken<'_>) -> Result<bool> { self.bitmap.all_marked(cancel) }
}
