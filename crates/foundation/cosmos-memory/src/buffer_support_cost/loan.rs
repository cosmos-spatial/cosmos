//! LoanBuffer/prefix 七条完整控制链；未选中字段也必须成功。

use core::{mem::MaybeUninit,ops::RangeTo};
use cosmos_foundation::{CancellationToken,Error,Result,error_new_control_cost,cancellation_token_control_cost};
use crate::{BufferElement,LoanBuffer};
use super::{arithmetic::{frame,size},record::LoanControlCosts};

pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) token: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    Inputs { error: error_new_control_cost(), token: cancellation_token_control_cost() }
}

/// 按真实 T 完整计算 len/capacity/slice/append/truncate/mut_slice/fill。
/// 任一尺寸、必需输入或子链失败即整个 None，不允许消费者只保留投影成功。
/// fill_step 保留三个 bool、四个 usize 及 max(token,write,error)；未知严格传播。
/// 固定项数时间/空间 O(1)，无分配、实际 loan 或共享状态；仅用于 const 组合。
pub(super) const fn compute<T: BufferElement>(leaf: &Inputs) -> Option<LoanControlCosts> {
    let len = match frame(&[(1,size::<&LoanBuffer<'_,T>>()),(1,size::<usize>())],&[]) {
        Some(value) => value, None => return None,
    };
    let capacity = match frame(&[(1,size::<&LoanBuffer<'_,T>>()),(1,size::<usize>())],&[]) {
        Some(value) => value, None => return None,
    };
    let prefix_index = frame(&[(1,size::<&[MaybeUninit<T>]>()),(1,size::<RangeTo<usize>>()),
        (1,size::<&[MaybeUninit<T>]>())],&[]);
    let assume_init = frame(&[(1,size::<&[MaybeUninit<T>]>()),(1,size::<&[T]>())],&[]);
    let prefix_slice = frame(&[(1,size::<&[MaybeUninit<T>]>()),(1,size::<usize>()),
        (1,size::<RangeTo<usize>>()),(1,size::<&[MaybeUninit<T>]>()),(1,size::<&[T]>())],
        &[prefix_index,assume_init]);
    let slice = match frame(&[(1,size::<&LoanBuffer<'_,T>>()),(1,size::<&[T]>())],&[prefix_slice]) {
        Some(value) => value, None => return None,
    };
    let write = frame(&[(1,size::<&mut MaybeUninit<T>>()),(1,size::<T>()),(1,size::<&mut T>())],&[]);
    let prefix_append = frame(&[(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<&mut usize>()),(1,size::<T>()),
        (1,size::<bool>()),(1,size::<&mut MaybeUninit<T>>()),(1,size::<&mut T>()),
        (1,size::<Result<()>>()),(1,size::<Error>())],&[write,leaf.error]);
    let append = match frame(&[(1,size::<&mut LoanBuffer<'_,T>>()),(1,size::<T>()),
        (1,size::<Result<()>>()),(1,size::<Error>())],&[prefix_append]) {
        Some(value) => value, None => return None,
    };
    let prefix_truncate = frame(&[(1,size::<&mut usize>()),(1,size::<usize>()),(1,size::<bool>()),
        (1,size::<Result<()>>()),(1,size::<Error>())],&[leaf.error]);
    let truncate = match frame(&[(1,size::<&mut LoanBuffer<'_,T>>()),(1,size::<usize>()),
        (1,size::<Result<()>>()),(1,size::<Error>())],&[prefix_truncate]) {
        Some(value) => value, None => return None,
    };
    let mut_index = frame(&[(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<RangeTo<usize>>()),
        (1,size::<&mut [MaybeUninit<T>]>())],&[]);
    let mut_assume = frame(&[(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<&mut [T]>())],&[]);
    let prefix_mut = frame(&[(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<usize>()),
        (1,size::<RangeTo<usize>>()),(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<&mut [T]>())],
        &[mut_index,mut_assume]);
    let mut_slice = match frame(&[(1,size::<&mut LoanBuffer<'_,T>>()),(1,size::<&mut [T]>())],&[prefix_mut]) {
        Some(value) => value, None => return None,
    };
    let fill_step = frame(&[(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<&mut usize>()),
        (1,size::<usize>()),(1,size::<T>()),(1,size::<CancellationToken<'_>>()),(3,size::<bool>()),
        (4,size::<usize>()),(1,size::<&mut MaybeUninit<T>>()),(1,size::<&mut T>()),
        (1,size::<Result<()>>()),(1,size::<Error>())],&[leaf.token,write,leaf.error]);
    let prefix_fill = frame(&[(1,size::<&mut [MaybeUninit<T>]>()),(1,size::<&mut usize>()),
        (1,size::<usize>()),(1,size::<T>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<()>>()),(1,size::<bool>()),(1,size::<Result<()>>()),(1,size::<Error>())],&[fill_step]);
    let fill = match frame(&[(1,size::<&mut LoanBuffer<'_,T>>()),(1,size::<usize>()),(1,size::<T>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(1,size::<Error>())],&[prefix_fill]) {
        Some(value) => value, None => return None,
    };
    Some(LoanControlCosts { len,capacity,slice,append,truncate,mut_slice,fill })
}

/// 从真实基础叶报价取得完整七字段 Loan 描述；仅适用 sealed u8/u32/u64。
/// 未选中字段失败也整体 None；返回普通数值，不取得 loan、存储或认证权限。
/// 时间/空间 O(1)，无分配、生命周期或并发前件；须 const 消费，费用不含
/// 运行期报价求值辅助帧，不代表机器栈/ABI/spill 或平台成本上界。
pub const fn loan_control_costs<T: BufferElement>() -> Option<LoanControlCosts> {
    const { compute::<T>(&inputs()) }
}
