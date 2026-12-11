use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, LoanBuffer};
use crate::{Domain, PermutationView, Position, SortedIndices, U64KeySource};
use crate::u64_cost::{layout, leaves, loan, old_query, source};
use super::{algorithm, bitmap};

/// 固定四owner排列消费者的C05B，按已批准完整帧计算，不是通用费用池。
///
/// E须另以受检算术组合2E03B<u64>+2E03B<u8>+C05A+C05B，完整块容量
/// 与实际输入借用另计；仅适用具名规划/成功适配/直接拒绝宿主。泛型
/// inline const完成全部尺寸、checked加乘和max，运行期O(1)时间/空间，
/// 无项表、申请、回调、unsafe或共享写。不可表示返回表示容量错误；
/// 平台栈/spill和共享内部成本另核，不把本费用当完整平台硬界。
pub fn permutation_control_cost<K>() -> Result<u64> {
    let value = const { compute::<K>() };
    match value {
        Some(bytes) => Ok(bytes),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

pub(crate) const fn compute<K>() -> Option<u64> {
    let leaf = take_cost!(leaves::compute());
    let loan64 = take_cost!(loan::compute::<u64>());
    let loan8 = take_cost!(loan::compute::<u8>());
    let source = take_cost!(source::compute::<K>(&leaf));
    let bitmap = take_cost!(bitmap::compute(&leaf,&loan8));
    let algorithms = take_cost!(algorithm::compute::<K>(&leaf,&loan64,&source,&bitmap));
    let layout64 = take_cost!(layout::compute::<u64>());
    let layout8 = take_cost!(layout::compute::<u8>());
    let layout_query64 = take_cost!(layout::allocation_query::<u64>());
    let layout_query8 = take_cost!(layout::allocation_query::<u8>());
    let query = total!(bytes!(Option<u64>),bytes!(u64),bytes!(Result<u64>),bytes!(Error),leaf.error);
    let old_query = take_cost!(old_query::compute());
    let h_plan = total!(bytes!(&[u64]),bytes!(CancellationToken<'_>),bytes!(U64KeySource<'_,K>),
        bytes!(Domain<K>),copies!(3,BufferLayout<u64>),bytes!(BufferLayout<u8>),copies!(12,u64),
        bytes!(Option<u64>),bytes!(u64),bytes!(Result<u64>),bytes!(Result<()>),bytes!(Error));
    let plan = total!(h_plan,largest!(source.new,source.domain_new,layout64,layout8,layout_query64,layout_query8,bitmap.bytes,
        old_query,query,source.len,leaf.base_add,leaf.base_to_u64,leaf.base_to_usize,leaf.to_u64,leaf.to_usize));
    // ledger引用由第二份E64入口D覆盖；此处不能再借用活动申请链M。
    let h_run = total!(h_plan,copies!(3,LoanBuffer<'_,u64>),bytes!(LoanBuffer<'_,u8>),
        bytes!(SortedIndices<'_,'_,'_,K>),bytes!(PermutationView<'_,'_,'_,'_,K>),copies!(2,Position<'_,K>),
        bytes!(&U64KeySource<'_,K>),bytes!(&Domain<K>),copies!(3,BufferLayout<u64>),bytes!(BufferLayout<u8>),
        bytes!(CancellationToken<'_>),bytes!(&[u64]),
        bytes!(Result<SortedIndices<'_,'_,'_,K>>),bytes!(Result<PermutationView<'_,'_,'_,'_,K>>),
        bytes!(Result<Position<'_,K>>),bytes!(Result<u64>),bytes!(Result<()>),bytes!(Result<()>),bytes!(Error));
    let run = total!(h_run,largest!(algorithms.adapt,algorithms.check,algorithms.to_old,
        algorithms.to_new,algorithms.len,source.domain_position,source.read));
    Some(largest!(plan,run))
}
