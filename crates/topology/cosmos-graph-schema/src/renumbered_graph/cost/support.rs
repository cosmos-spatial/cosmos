use super::arithmetic::{size as s,sum,maximum};
/// 本包新增标准接口TCB：精确参数、完整返回；不声称其平台内部成本为零。
pub(super) const fn quote()->Option<u64>{maximum(&[
    cosmos_memory::buffer_layout_capacity_control_cost::<u64>(),
    cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>(),
    sum(&[(1,s::<&[usize]>()),(1,s::<usize>()),(1,s::<Option<&usize>>())]),
    usize_get_mut(),
    sum(&[(1,s::<&[u64]>()),(1,s::<usize>()),(1,s::<Option<(&[u64],&[u64])>>())]),
])}


/// 原 usize 可变片 get_mut 标准接口叶；旧完整 support 与新布局投影共享。独立标准库内部成本按既定 TCB。

pub(super) const fn usize_get_mut()->Option<u64>{sum(&[(1,s::<&mut[usize]>()),(1,s::<usize>()),(1,s::<Option<&mut usize>>())])}
