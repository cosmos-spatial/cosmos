//! BufferLayout/StorageExtent 的完整描述，三个查询的失败集合各自独立。

use core::alloc::{Layout, LayoutError};
use cosmos_foundation::{Error, Result, StorageExtent, error_new_control_cost,
    native_u64_checked_binary_control_cost, checked_u64_binary_control_cost,
    checked_u64_to_usize_control_cost, checked_usize_to_u64_control_cost};
use crate::{BufferElement, BufferLayout};
use super::arithmetic::{frame,size};

pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) native_add: Option<u64>,
    pub(super) base_add: Option<u64>,
    pub(super) base_to_usize: Option<u64>,
    pub(super) base_to_u64: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    Inputs { error: error_new_control_cost(), native_add: native_u64_checked_binary_control_cost(),
        base_add: checked_u64_binary_control_cost(), base_to_usize: checked_u64_to_usize_control_cost(),
        base_to_u64: checked_usize_to_u64_control_cost() }
}

/// 完整工厂链；原生 LayoutError、StorageExtent 与各完整返回均保留。
/// T 仅取 sealed 的 u8/u32/u64 实际布局；任一必需 None 或溢出即 None。
/// 时间/空间 O(1)，无分配或共享状态；私有 Inputs 只用于真实绑定/合同注入。
pub(super) const fn compute<T: BufferElement>(leaf: &Inputs) -> Option<u64> {
    let ok_u64 = frame(&[(1,size::<Option<u64>>()),(1,size::<Error>()),
        (1,size::<Result<u64>>()),(1,size::<Error>())],&[]);
    let ok_usize = frame(&[(1,size::<Option<usize>>()),(1,size::<Error>()),
        (1,size::<Result<usize>>()),(1,size::<Error>())],&[]);
    let align = frame(&[(2,size::<u64>()),(1,size::<u64>()),(1,size::<Option<u64>>())],&[leaf.native_add]);
    let extent = frame(&[(4,size::<u64>()),(1,size::<Error>()),(2,size::<u64>()),(1,size::<usize>()),
        (2,size::<Option<u64>>()),(1,size::<Option<usize>>()),(2,size::<Result<u64>>()),
        (1,size::<Result<usize>>()),(1,size::<StorageExtent>()),(1,size::<Result<StorageExtent>>()),
        (1,size::<Error>())],&[leaf.base_add,align,leaf.base_to_usize,ok_u64,ok_usize]);
    let request_size = frame(&[(1,size::<&StorageExtent>()),(1,size::<usize>())],&[]);
    let native_layout = frame(&[(2,size::<usize>()),
        (1,size::<core::result::Result<Layout,LayoutError>>())],&[]);
    let size_or_align = size::<usize>();
    frame(&[(1,size::<u64>()),(1,size::<Error>()),(2,size::<u64>()),
        (1,size::<StorageExtent>()),(1,size::<Layout>()),(2,size::<Option<u64>>()),
        (1,size::<Option<usize>>()),(1,size::<Result<StorageExtent>>()),
        (1,size::<core::result::Result<Layout,LayoutError>>()),(2,size::<Result<u64>>()),
        (1,size::<Result<usize>>()),(1,size::<Result<BufferLayout<T>>>()),(1,size::<Error>())],
        &[leaf.error,leaf.base_to_u64,leaf.base_to_usize,ok_u64,ok_usize,
            extent,request_size,native_layout,size_or_align])
}

/// BufferLayout::for_capacity 的完整控制费用，按真实 T 形成完整 Result。
/// 必需项未知/溢出则 None；不签发 Layout、存储或准入。时间/空间 O(1)，
/// 无分配、生命周期或并发前件；消费者须 const 求值，非机器栈/ABI/spill 上界。
pub const fn buffer_layout_for_capacity_control_cost<T: BufferElement>() -> Option<u64> {
    const { compute::<T>(&inputs()) }
}

/// 独立 allocation_bytes 查询，保留 Layout::size 与包装父帧；不依赖工厂成功。
/// 任一尺寸/加法不可表示则 None；时间/空间 O(1)，无分配或共享状态。
/// 仅供 const 消费，完整对象描述不替代机器栈、平台成本或资源准入。
pub const fn buffer_layout_allocation_bytes_control_cost<T: BufferElement>() -> Option<u64> {
    let native_size = frame(&[(1,size::<&Layout>()),(1,size::<usize>())],&[]);
    frame(&[(1,size::<&BufferLayout<T>>()),(1,size::<usize>()),(1,size::<u64>())],&[native_size])
}

/// 独立 capacity 查询，完整保留两个操作数、usize 返回和串行子链 max。
/// Layout::size 与 size_of::<T> 均必需；不依赖工厂成功，不以内联删槽。
/// 未知/溢出则 None，时间/空间 O(1)，无分配或共享状态；仅供 const 消费，
/// 该源码对象描述不替代机器栈/ABI/spill 或准入证明。
pub const fn buffer_layout_capacity_control_cost<T: BufferElement>() -> Option<u64> {
    let native_size = frame(&[(1,size::<&Layout>()),(1,size::<usize>())],&[]);
    let element_size = size::<usize>();
    frame(&[(1,size::<&BufferLayout<T>>()),(2,size::<usize>()),(1,size::<usize>())],
        &[native_size,element_size])
}
