//! RBF05A唯一逐帧总式及运行期查询；所有辅助计算在泛型inline const中完成。

use super::{algorithm, layout, leaves, loan, old_query, source};
use core::ops::Range;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, LoanBuffer};
use crate::{Position, SortedIndices, U64KeySource};

/// 返回固定整数索引具名消费者的C05，完整包含算法与规划控制链。
///
/// 仅适用任务帧表规定的非递归调用及保留槽；E05还须受检组合2*E03B。
/// 工作块完整容量、输入借用、平台栈/spill和共享内部成本分别核算。
/// 查询运行期O(1)/O(1)，不建项表、申请、回调或依赖Runtime；不可表示返回
/// RepresentationCapacityExceeded。这不是完整进程或平台资源准入证明。
pub fn u64_index_control_cost<K>() -> Result<u64> {
    let value = const { compute_control_cost::<K>() };
    match value {
        Some(bytes) => Ok(bytes),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 同一已核定控制链的编译期报价，供固定入口覆盖组合使用。
pub const fn u64_index_static_control_cost<K>() -> Option<u64> {
    compute_control_cost::<K>()
}

/// 同一薄查询的唯一执行费用描述；error 是完整 Error::new 子链。
/// 返回完整 Option/u64/Result/Error 槽之和；未知或溢出返回 None。
/// 仅 const 规划，O(1)/O(1)，无分配、身份形成、借用逃逸或共享状态。
pub(super) const fn query_execution_control_cost(error: Option<u64>) -> Option<u64> {
    let error = take_cost!(error);
    Some(total!(bytes!(Option<u64>),bytes!(u64),bytes!(Result<u64>),bytes!(Error),error))
}

const fn compute_control_cost<K>() -> Option<u64> {
    let leaf = take_cost!(leaves::compute());
    let loan = take_cost!(loan::compute::<u64>());
    let source = take_cost!(source::compute::<K>(&leaf));
    let algorithms = take_cost!(algorithm::compute::<K>(&leaf,&loan,&source));
    let layout = take_cost!(layout::compute::<u64>());
    let old_query = take_cost!(old_query::compute());
    let new_query = take_cost!(query_execution_control_cost(Some(leaf.error)));
    let h_plan = total!(copies!(2,&[u64]),bytes!(U64KeySource<'_,K>),copies!(3,BufferLayout<u64>),
        bytes!(CancellationToken<'_>),copies!(8,u64),bytes!(Option<u64>),bytes!(Result<u64>),
        bytes!(Result<()>),bytes!(Error));
    let plan = total!(h_plan,largest!(source.new,layout,old_query,new_query,
        leaf.base_add,leaf.base_to_u64,leaf.base_to_usize,leaf.to_u64,leaf.to_usize,leaf.count));
    let h_run = total!(h_plan,copies!(3,LoanBuffer<'_,u64>),bytes!(SortedIndices<'_,'_,'_,K>),
        bytes!(&[u64]),bytes!(Range<u64>),bytes!(Position<'_,K>),
        // 原定义身份批准的运行helper独立参数、顺序结果槽及完整返回。
        bytes!(&U64KeySource<'_,K>),bytes!(&[u64]),copies!(3,BufferLayout<u64>),bytes!(CancellationToken<'_>),
        bytes!(Result<SortedIndices<'_,'_,'_,K>>),bytes!(Result<&[u64]>),bytes!(Result<Range<u64>>),
        bytes!(Result<Position<'_,K>>),bytes!(Result<u64>),bytes!(Result<()>),bytes!(Error));
    let run = total!(h_run,largest!(algorithms.sort,algorithms.lower,algorithms.upper,algorithms.equal,
        algorithms.group,algorithms.prefix,source.position,source.resolve,source.read,source.source_at,source.view_len));
    Some(largest!(plan,run))
}
