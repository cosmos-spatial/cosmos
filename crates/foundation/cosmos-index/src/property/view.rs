use cosmos_foundation::Result;
use crate::{Domain, Position};
use crate::u64_common::{read_u64, to_usize};

/// 真实具体域与完整只读标量列；仅实际来源适配和完整迁移能构造。
///
/// 字段限property模块；无任意域加切片工厂、重绑、Default或可写导出。
/// 值为位置无关的精确u64，0/MAX均为普通值，不解释为引用或缺省。
/// 视图分别借实际域与值存储；只提供完整候选，不签发业务关联/Checker资格。
pub struct U64PropertyView<'d, 'v, K> {
    pub(super) domain: &'d Domain<K>,
    pub(super) values: &'v [u64],
}

impl<'d, K> U64PropertyView<'d, '_, K> {
    /// 真实域长度，O(1)，不解除具体身份或值存储借用。
    pub fn len(&self) -> u64 { self.domain.len() }

    /// 形成仅借实际域的范围内位置；越界为IIV，O(1)，无申请。
    pub fn position(&self, index: u64) -> Result<Position<'d, K>> {
        self.domain.position(index)
    }

    /// 先核真实域再受检换算和读取；外域ContractMismatch优先于范围错误。
    /// O(1)，精确u64，无申请、回调或共享写；不返回存储引用。
    pub fn read(&self, position: Position<'_, K>) -> Result<u64> {
        let resolved = self.domain.resolve(position);
        let index = resolved?;
        let converted = to_usize(index);
        let machine = converted?;
        read_u64(self.values, machine)
    }
}
