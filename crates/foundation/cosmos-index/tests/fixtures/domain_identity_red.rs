#![forbid(unsafe_code)]

//! 隔离 RED：故意只核长度和位置，遗漏同一具体域对象的来源检查。

use core::marker::PhantomData;
use cosmos_foundation::{Error, ErrorCode, Result};

struct Domain<K> {
    len: u64,
    kind: PhantomData<fn(K) -> K>,
}

struct Position<'d, K> {
    domain: &'d Domain<K>,
    index: u64,
}

impl<K> Domain<K> {
    fn new(len: u64) -> Self {
        Self { len, kind: PhantomData }
    }

    /// 只从活跃域形成范围内位置；返回值借用该具体对象，时间和空间 O(1)。
    fn position(&self, index: u64) -> Result<Position<'_, K>> {
        if index >= self.len {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        Ok(Position { domain: self, index })
    }

    /// 故意错误的替身：来源长度相等且位置在界内时接受，遗漏对象身份。
    ///
    /// 输入均为活跃借用，无解引用原始指针、分配、回调或共享可变状态。
    /// 时间和额外空间 O(1)，本函数只供下方目标反例杀死。
    fn resolve_by_length(&self, position: Position<'_, K>) -> Result<u64> {
        if position.domain.len != self.len {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        if position.index >= self.len {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        Ok(position.index)
    }
}

#[test]
fn same_type_same_length_domain_must_reject_foreign_position() {
    struct Item;
    let source = Domain::<Item>::new(4);
    let destination = Domain::<Item>::new(4);
    assert!(!core::ptr::eq(&source, &destination));
    assert_eq!(source.len, destination.len);
    let foreign = source.position(2).expect("反例位置在来源域内");
    assert_eq!(
        destination.resolve_by_length(foreign),
        Err(Error::new(ErrorCode::ContractMismatch)),
        "同类型同长度的不同具体域必须拒绝外域位置"
    );
}
