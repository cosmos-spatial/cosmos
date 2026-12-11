use core::alloc::Layout;
use core::marker::PhantomData;
use core::mem::{MaybeUninit, size_of};
use core::ops::RangeTo;
use core::ptr::NonNull;
use core::sync::atomic::AtomicUsize;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_usize_to_u64};
use crate::{BufferElement, Frozen, OwnedBuffer};
use crate::raw::RawAllocation;
use super::{SharedBuffer, UniqueShared};
use super::inner::SharedInner;

/// 完整控制块的类型化布局事实，包含padding和载荷owner元数据。
/// 私有Layout仅由工厂形成，可复制布局但不拥有存储或签发初始化权限。
#[derive(Clone, Copy)]
pub struct SharedControlLayout<T: BufferElement> {
    layout: Layout,
    element: PhantomData<T>,
}

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }

impl<T: BufferElement> SharedControlLayout<T> {
    /// 由真实SharedInner类型形成完整Layout，受检确认请求可精确表示为u64。
    /// O(1)，无申请、回调、账目副作用；元素域封闭，无动态count布局路径。
    pub fn for_type() -> Result<Self> {
        let layout = Layout::new::<SharedInner<T>>();
        checked_usize_to_u64(layout.size()).ok_or_else(capacity)?;
        Ok(Self { layout, element: PhantomData })
    }

    /// 工厂已受检u64表示，转换精确；返回完整控制申请量，O(1)。
    pub fn allocation_bytes(&self) -> u64 { self.layout.size() as u64 }

    pub(super) fn native(self) -> Layout { self.layout }
}

/// 固定attach局部成本：两个完整SharedInner值和两个AtomicUsize值。
/// 不导出私有SharedInner；所有转换、乘积及和受检，错误为表示容量错误。
/// O(1)，无申请或回调；规划自身与实际平台栈由外层在调用前另外核算。
pub fn shared_attach_control_cost<T: BufferElement>() -> Result<u64> {
    checked_add(
        checked_mul(checked_usize_to_u64(size_of::<SharedInner<T>>()).ok_or_else(capacity)?, 2).ok_or_else(capacity)?,
        checked_mul(checked_usize_to_u64(size_of::<AtomicUsize>()).ok_or_else(capacity)?, 2).ok_or_else(capacity)?,
    ).ok_or_else(capacity)
}

fn size<T>() -> Result<u64> { checked_usize_to_u64(size_of::<T>()).ok_or_else(capacity) }

fn sum(terms: &[(u64,u64)]) -> Result<u64> {
    let mut total = 0;
    for &(count,value) in terms {
        total = checked_add(total,checked_mul(count,value).ok_or_else(capacity)?).ok_or_else(capacity)?;
    }
    Ok(total)
}

/// 具名共享只读查询链的完整固定控制覆盖；私有类型只在Memory内实取布局。
/// 覆盖Unique/Shared到Owned/Raw/prefix的参数、返回引用与切片、范围及标量。
/// 所有转换、常数乘积和受检，错误为表示容量错误；O(1)，无申请或回调。
/// 规划查询自身和实际平台栈在调用前另核，不能作为完整进程内存上界。
pub fn shared_query_control_cost<T: BufferElement>() -> Result<u64> {
    sum(&[
        (4,size::<&SharedBuffer<T>>()?), (4,size::<&UniqueShared<T>>()?),
        (3,size::<&SharedInner<T>>()?), (2,size::<&OwnedBuffer<T,Frozen>>()?),
        (4,size::<&RawAllocation<T>>()?), (2,size::<&SharedControlLayout<T>>()?),
        (2,size::<&Layout>()?), (2,size::<&NonNull<SharedInner<T>>>()?),
        (6,size::<&[MaybeUninit<T>]>()?), (6,size::<&[T]>()?),
        (2,size::<RangeTo<usize>>()?), (8,size::<u64>()?), (6,size::<usize>()?),
        (3,size::<bool>()?),
    ])
}
