use cosmos_foundation::{Error, ErrorCode, Result};
use crate::u64_cost::{layout, leaves, loan, old_query, source};
use super::{algorithm, planning};

/// 返回具名u64标量属性链的C05C2，不包含外层保留帧、真实块或输入借用。
///
/// 完整消费者另受检组合E03B两种元素、C03E两种元素、C_outer及三块完整容量；
/// 旧完整排列成本仅作子调用的保守上界，不能充作外层对象费用池。全部实际
/// sizeof、加乘及非主导链在泛型inline const计算并传播None，运行期只匹配
/// Option，O(1)/O(1)，无项表、申请、回调或共享写。不可表示返回表示容量错误。
/// 平台栈/spill和OS/CRT共享内部成本另核，不签发完整资源或Checker资格。
pub fn u64_property_control_cost<K>() -> Result<u64> {
    let value = const { compute::<K>() };
    match value {
        Some(bytes) => Ok(bytes),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

pub(super) const fn compute<K>() -> Option<u64> {
    let leaf = take_cost!(leaves::compute());
    let loan = take_cost!(loan::compute::<u64>());
    let source = take_cost!(source::compute::<K>(&leaf));
    let bound = take_cost!(crate::permutation_cost::checked_permutation_cost::<K>());
    let property = take_cost!(algorithm::compute::<K>(&leaf,&loan,&source,bound));
    let plan = take_cost!(planning::compute(&leaf));
    let layout64 = take_cost!(layout::compute::<u64>());
    let layout8 = take_cost!(layout::compute::<u8>());
    let bytes64 = take_cost!(layout::allocation_query::<u64>());
    let bytes8 = take_cost!(layout::allocation_query::<u8>());
    let old_query = take_cost!(old_query::compute());
    Some(largest!(property.domain,property.values,property.scalar,property.len,property.position,
        property.read,property.permutation,property.domains,property.step,property.migrate,
        source.new,source.len,source.domain_new,source.domain_position,source.domain_resolve,
        layout64,layout8,bytes64,bytes8,plan.slice_len,plan.size_of_u64,leaf.base_to_u64,
        plan.base_add,plan.base_mul,plan.base_sub,plan.ok_or,old_query,plan.query,leaf.error,bound))
}
