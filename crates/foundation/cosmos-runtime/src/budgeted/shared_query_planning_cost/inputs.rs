//! 实取原共享业务查询四张项表的完整执行槽，不复制其业务count公式。

use cosmos_foundation::{Error, Result};

type Pair = (u64, u64);

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    pub held: [(u64, Option<u64>); 16],
    pub children: [Option<u64>; 3],
}

/// 完整类型size精确转u64；超出表示返回None，O(1)，无分配或共享状态。
const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

/// 四张表依次21/18/14/6项；保留59Pair表达式、118成功整数和56完整费用Result。
/// 四个sum的数组引用/切片/完整Result与具名prepare/finish/share亦分别保留。
/// 整体数组、Pair表达式和成功值分别计为保守覆盖，不宣称同时实际物化或紧界。
/// 无T值进入执行帧；输入子链顺序为Q03B、Q_attach、Q_read，不能忽略第一项未知。
/// 固定项数下时间/辅助空间O(1)，无分配、回调或共享状态变化。
pub(super) const fn inputs(
    two_buffer_query: Option<u64>,
    attach_query: Option<u64>,
    read_query: Option<u64>,
) -> Inputs {
    Inputs {
        held: [
            (1, size::<[Pair; 21]>()), (1, size::<[Pair; 18]>()),
            (1, size::<[Pair; 14]>()), (1, size::<[Pair; 6]>()),
            (59, size::<Pair>()), (118, size::<u64>()), (56, size::<Result<u64>>()),
            (1, size::<&[Pair; 21]>()), (1, size::<&[Pair; 18]>()),
            (1, size::<&[Pair; 14]>()), (1, size::<&[Pair; 6]>()),
            (4, size::<&[Pair]>()), (4, size::<Result<u64>>()),
            (3, size::<u64>()), (1, size::<Result<u64>>()), (1, size::<Error>()),
        ],
        children: [two_buffer_query, attach_query, read_query],
    }
}
