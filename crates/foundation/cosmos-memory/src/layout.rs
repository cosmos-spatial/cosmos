use core::alloc::Layout;
use core::marker::PhantomData;
use core::mem::{align_of, size_of};

use cosmos_foundation::{Error, ErrorCode, Result, checked_storage_extent};
use cosmos_foundation::checked::{checked_u64_to_usize, checked_usize_to_u64};

use crate::BufferElement;

/// 类型化完整请求事实；可复制但不拥有存储或签发资源准入。
///
/// 私有 Layout 保证容量乘元素大小可表示于 usize 且不超过 isize::MAX；
/// sealed 元素域无零大小类型，size 是 align 的倍数，无额外增长余量。
#[derive(Clone, Copy)]
pub struct BufferLayout<T: BufferElement> {
    layout: Layout,
    element: PhantomData<T>,
}

impl<T: BufferElement> BufferLayout<T> {
    /// 受检形成 count 个元素的完整请求；所有尺寸错误返回表示容量错误。
    ///
    /// count 可为零；零路径仍核验元素及对齐。O(1) 时间/额外空间，
    /// 无申请、账目副作用、回调或 panic，无共享可变状态。
    pub fn for_capacity(count: u64) -> Result<Self> {
        let error = Error::new(ErrorCode::RepresentationCapacityExceeded);
        let element = checked_usize_to_u64(size_of::<T>()).ok_or(error)?;
        let alignment = checked_usize_to_u64(align_of::<T>()).ok_or(error)?;
        let extent = checked_storage_extent(count, element, alignment, u64::MAX, error)?;
        checked_u64_to_usize(count).ok_or(error)?;
        match Layout::from_size_align(extent.request_size(), align_of::<T>()) {
            Ok(layout) => Ok(Self { layout, element: PhantomData }),
            Err(_) => Err(error),
        }
    }

    /// 返回完整元素容量；工厂保证整除，O(1)，不取得存储。
    pub fn capacity(&self) -> usize {
        self.layout.size() / size_of::<T>()
    }

    /// 返回完整申请字节；来源为可精确表示的 u64，O(1)。
    pub fn allocation_bytes(&self) -> u64 {
        self.layout.size() as u64
    }

    pub(crate) fn native(self) -> Layout {
        self.layout
    }
}
