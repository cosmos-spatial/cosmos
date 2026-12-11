//! 共享控制布局工厂及字节查询的编译期执行覆盖；不替代动态块字节数。

use core::{alloc::Layout, marker::PhantomData};
use cosmos_foundation::{Error, Result};
use crate::BufferElement;
use super::super::SharedControlLayout;
use super::{arithmetic::{frame, size}, leaves};

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    pub for_type: [(u64, Option<u64>); 11],
    pub for_type_children: [Option<u64>; 4],
    pub allocation_bytes: [(u64, Option<u64>); 5],
    pub allocation_bytes_children: [Option<u64>; 1],
}

/// 标准完整接口为Layout::new的返回，以及Layout::size的借用参数与usize返回。
/// 工厂保留完整Self/Result及PhantomData，不以零大小猜测替代真实尺寸。
/// allocation_bytes的cast由原工厂的u64可表示不变量保证精确。
/// 固定项数下时间/辅助空间O(1)，无实际布局申请或共享状态变化。
pub(super) const fn inputs<T: BufferElement>() -> Inputs {
    let leaf = leaves::compute();
    let layout_new = size::<Layout>();
    let layout_size = frame(&[(1, size::<&Layout>()), (1, size::<usize>())], &[]);
    Inputs {
        for_type: [
            (1, size::<Layout>()), (1, size::<&Layout>()), (1, size::<usize>()),
            (1, size::<Option<u64>>()), (1, size::<Result<u64>>()), (1, size::<u64>()),
            (1, size::<SharedControlLayout<T>>()), (1, size::<PhantomData<T>>()),
            (1, size::<Result<SharedControlLayout<T>>>()), (1, size::<Error>()),
            (1, Some(0)), // 无捕获capacity函数项，已知ZST。
        ],
        for_type_children: [layout_new, layout_size, leaf.size, leaf.ok_or_else],
        allocation_bytes: [
            (1, size::<&SharedControlLayout<T>>()), (1, size::<&Layout>()),
            (1, size::<usize>()), (1, size::<u64>()), (1, size::<u64>()),
        ],
        allocation_bytes_children: [layout_size],
    }
}

/// 独立保留工厂及字节查询分支的真实聚合接缝；O(1)，失败不产出部分费用。
pub(super) const fn for_type(inputs: &Inputs) -> Option<u64> {
    frame(&inputs.for_type, &inputs.for_type_children)
}

/// 字节查询真实分支单独受检聚合，供最终max消费；O(1)，无状态或拥有变化。
pub(super) const fn allocation_bytes(inputs: &Inputs) -> Option<u64> {
    frame(&inputs.allocation_bytes, &inputs.allocation_bytes_children)
}

/// 两分支均先成功才取最大值，非主导None也整体未知；时间/辅助空间O(1)。
pub(super) const fn aggregate(inputs: Inputs) -> Option<u64> {
    frame(&[], &[for_type(&inputs), allocation_bytes(&inputs)])
}

/// 返回SharedControlLayout工厂与allocation_bytes两条完整控制链的最大覆盖。
///
/// 按真实完整SharedControlLayout<T>/Result取型，适用封闭u8/u32/u64元素域。
/// 尺寸、乘加、所有候选均受检，未知/溢出返回None；不形成Error或日志。
/// 消费者须const/inline const求值；动态控制块字节仍由原allocation_bytes取得。
/// 本值不含自身运行期求值辅助帧、消费者父帧、机器栈/ABI/spill或平台内部成本。
/// 固定项数下时间/辅助空间O(1)，无分配、IO、回调、unsafe、拥有或共享状态变化。
pub const fn shared_control_layout_control_cost<T: BufferElement>() -> Option<u64> {
    aggregate(inputs::<T>())
}
