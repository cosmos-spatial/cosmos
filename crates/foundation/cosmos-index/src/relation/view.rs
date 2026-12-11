use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{Domain, Position};
use crate::u64_common::{read_u64, to_usize};

/// 完整结构检查后的有序一般关系，只借两实际域和两张只读表。
///
/// 字段仅关系模块可见；无默认、外部拼装、重绑或可写导出。空行、重复
/// 与未覆盖均保留；结果不证明来源业务真实、总性、覆盖或删除许可。
pub struct RelationView<'s, 't, 'o, 'a, S, T> {
    pub(super) source_domain: &'s Domain<S>,
    pub(super) target_domain: &'t Domain<T>,
    pub(super) offsets: &'o [u64],
    pub(super) targets: &'a [u64],
}

impl<'t, S, T> RelationView<'_, 't, '_, '_, S, T> {
    /// 依次核源域和目标域的实际对象身份，任一错为ContractMismatch。
    /// 空域、零出现及全空行均完整核验；O(1)/O(1)，无申请或共享写，
    /// 不重绑、不导出原表，也不认证业务来源覆盖。
    pub fn check_domains(&self, source: &Domain<S>, target: &Domain<T>) -> Result<()> {
        let mut matches = core::ptr::eq(self.source_domain, source);
        if !matches { return Err(Error::new(ErrorCode::ContractMismatch)); }
        matches = core::ptr::eq(self.target_domain, target);
        if !matches { return Err(Error::new(ErrorCode::ContractMismatch)); }
        Ok(())
    }

    /// 真实targets片的完整出现次数；重复计入，非唯一目标数或域长度。
    /// 长度受检转换失败为容量错误；O(1)/O(1)，只读且不缓存第二计数。
    pub fn total_target_count(&self) -> Result<u64> {
        let values = self.targets;
        let count = values.len();
        crate::u64_common::to_u64(count)
    }

    /// 源域行数；O(1)，无分配或共享写，不解除具体域身份。
    pub fn len(&self) -> u64 { self.source_domain.len() }

    /// 先核实际源域，再返回该行的有序出现次数，空行返回0。
    /// 错域 ContractMismatch，内部前件破坏 IIV；O(1)/O(1)，精确整数，
    /// 无分配、回调或共享写；不返回表借用，不将次数解释为集合基数。
    pub fn target_count(&self, source: Position<'_, S>) -> Result<u64> {
        let bounds_result = row_bounds(self, source);
        let bounds = bounds_result?;
        let (start, end) = bounds;
        let count = end - start;
        Ok(count)
    }

    /// 按行内出现号读取目标位置，保持重复及顺序，先核实际源域身份。
    /// 出现号越界或已证内部前件破坏为 IIV；错域 ContractMismatch。
    /// 返回值仅借真实目标域，可独立于关系表/视图和源域存活，不因此保留
    /// 在本关系内的成员资格。O(1)/O(1)，精确整数，无分配、回调或共享写。
    pub fn target_at(&self, source: Position<'_, S>, occurrence: u64) -> Result<Position<'t, T>> {
        let bounds_result = row_bounds(self, source);
        let bounds = bounds_result?;
        let (start, end) = bounds;
        let count = end - start;
        let invalid = occurrence >= count;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        // occurrence<count 且 end<=L，故精确和小于 end，不可能溢出。
        let absolute = start + occurrence;
        let converted = to_usize(absolute);
        let machine = converted?;
        let read = read_u64(self.targets, machine);
        let target = read?;
        self.target_domain.position(target)
    }
}

/// 先解析具体源位置再读一对已证边界；O(1)/O(1)，无申请或共享写。
/// 视图已证 n+1 可表示，index<n，故 machine+1 不溢出；两次读取受检。
/// 错域保留 ContractMismatch，其余内部前件破坏按既有 IIV 传播。
fn row_bounds<S, T>(view: &RelationView<'_, '_, '_, '_, S, T>, source: Position<'_, S>) -> Result<(u64, u64)> {
    let resolved = view.source_domain.resolve(source);
    let index = resolved?;
    let converted = to_usize(index);
    let machine = converted?;
    let next = machine + 1;
    let mut read = read_u64(view.offsets, machine);
    let start = read?;
    read = read_u64(view.offsets, next);
    let end = read?;
    let assembled = (start, end);
    Ok(assembled)
}
