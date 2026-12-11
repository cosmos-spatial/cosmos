use core::marker::PhantomData;
use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{DomainRange, Position};

/// 固定长度的具体逻辑域，类型参数不变；非ZST、无复制/默认/重绑入口。
///
/// 位置借用本对象而非全局ID；活跃借用阻止移动、覆盖和销毁。自然移动
/// 不保留旧地址。长度不证明真实数组可分配，也不证明外来旁列属于此域。
pub struct Domain<K> {
    len: u64,
    kind: PhantomData<fn(K) -> K>,
}

impl<K> Domain<K> {
    /// 建立固定u64逻辑域，含0和u64::MAX；O(1)，无申请/共享可变状态。
    pub fn new(len: u64) -> Self { Self { len, kind: PhantomData } }
    /// 精确逻辑长度，O(1)。
    pub fn len(&self) -> u64 { self.len }
    /// 逻辑域是否为空，O(1)。
    pub fn is_empty(&self) -> bool { self.len == 0 }

    /// 仅index<len形成借用本域的位置；否则IIV，O(1)，无申请。
    pub fn position(&self, index: u64) -> Result<Position<'_, K>> {
        if index >= self.len { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        Ok(Position::new(self, index))
    }

    /// 先核同一具体来源再核范围；错域ContractMismatch，内部非法位置IIV。
    /// O(1)，无申请/回调；相同类型、寿命或长度均不能代替对象身份。
    pub fn resolve(&self, position: Position<'_, K>) -> Result<u64> {
        if !core::ptr::eq(self, position.source()) { return Err(Error::new(ErrorCode::ContractMismatch)); }
        if position.index() >= self.len { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        Ok(position.index())
    }

    /// 建立无溢出定位范围；先核offset<=len及count<=len-offset，末端空合法。
    /// O(1)，不分配，不授予任意存储的读写权限。
    pub fn range(&self, offset: u64, count: u64) -> Result<DomainRange<'_, K>> {
        if offset > self.len || count > self.len - offset { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        Ok(DomainRange::new(self, offset, count))
    }
}

#[cfg(test)]
mod contract {
    use super::*;

    #[test]
    fn internal_invalid_position_is_iiv_and_foreign_origin_has_priority() {
        let a = Domain::<u8>::new(1);
        let b = Domain::<u8>::new(1);
        let invalid = Position::new(&a, u64::MAX);
        assert_eq!(a.resolve(invalid).unwrap_err().code, ErrorCode::InternalInvariantViolation);
        assert_eq!(b.resolve(invalid).unwrap_err().code, ErrorCode::ContractMismatch);
    }
}
