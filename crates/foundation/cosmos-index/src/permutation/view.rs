use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{Domain, Position};
use crate::u64_common::{read_u64, to_usize};

/// 完整检查得到的旧、新具体域间双射；p按新位置存旧位置，q为逆表。
///
/// 字段只在permutation模块可见，无拼装、重绑或可写导出入口。视图借住
/// 两域和全部映射存储，工作位图不延长结果寿命；本结果不签发图/属性资格。
pub struct PermutationView<'o, 'n, 'p, 'q, K> {
    pub(super) old_domain: &'o Domain<K>,
    pub(super) new_domain: &'n Domain<K>,
    pub(super) order: &'p [u64],
    pub(super) inverse: &'q [u64],
}

impl<'o, 'n, K> PermutationView<'o, 'n, '_, '_, K> {
    /// 分别核对真实旧、新域，空域也按对象身份比较；O(1)，无共享写。
    /// 任一端不匹配返回ContractMismatch；此检查不认证业务版本归属。
    pub fn check_domains(&self, old: &Domain<K>, new: &Domain<K>) -> Result<()> {
        let mut matches = core::ptr::eq(self.old_domain, old);
        if !matches { return Err(Error::new(ErrorCode::ContractMismatch)); }
        matches = core::ptr::eq(self.new_domain, new);
        if !matches { return Err(Error::new(ErrorCode::ContractMismatch)); }
        Ok(())
    }

    /// 双射两侧共同长度，O(1)，不解除具体域身份。
    pub fn len(&self) -> u64 { self.old_domain.len() }

    /// 先核新位置确属本目标域，再读取p并形成借旧域的位置。
    /// 错域ContractMismatch；已证内部前件破坏为IIV。O(1)，精确整数，
    /// 无申请/回调或共享写；返回值仅借旧域，可独立于映射继续存活。
    pub fn to_old(&self, new_position: Position<'_, K>) -> Result<Position<'o, K>> {
        let resolved = self.new_domain.resolve(new_position);
        let new_index = resolved?;
        let converted = to_usize(new_index);
        let machine = converted?;
        let read = read_u64(self.order, machine);
        let old_index = read?;
        self.old_domain.position(old_index)
    }

    /// 先核旧位置确属本来源域，再读取q并形成借新域的位置。
    /// 错域ContractMismatch；已证内部前件破坏为IIV。O(1)，无申请、
    /// 回调或共享写；返回值仅借新域，不继续借映射或旧域。
    pub fn to_new(&self, old_position: Position<'_, K>) -> Result<Position<'n, K>> {
        let resolved = self.old_domain.resolve(old_position);
        let old_index = resolved?;
        let converted = to_usize(old_index);
        let machine = converted?;
        let read = read_u64(self.inverse, machine);
        let new_index = read?;
        self.new_domain.position(new_index)
    }
}
