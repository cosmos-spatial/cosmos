//! 按真实完整类型独立展开三父，并以 u128 核每个组合节点；不调用生产 frame。

use cosmos_foundation::{Error, Result};
use cosmos_memory::BufferLayout;
use crate::NaturalCapacity;

fn s<T>() -> u128 { core::mem::size_of::<T>() as u128 }

pub(super) fn parents() -> [u128; 3] {
    [
        4 * s::<&NaturalCapacity>() + 4 * s::<usize>()
            + 8 * s::<Option<u64>>() + 16 * s::<u64>() + 8 * s::<Error>()
            + 2 * s::<Result<BufferLayout<u32>>>() + 4 * s::<BufferLayout<u32>>() + 2 * s::<Error>()
            + s::<(BufferLayout<u32>, BufferLayout<u32>)>()
            + s::<Result<(BufferLayout<u32>, BufferLayout<u32>)>>(),
        4 * s::<Option<u64>>() + 6 * s::<Result<u64>>() + 18 * s::<u64>() + 9 * s::<Error>(),
        9 * s::<u64>() + s::<bool>() + s::<Option<u64>>() + s::<Error>() + s::<Result<u64>>(),
    ]
}

/// 输入为已取得的下层 TCB 数值；先核全部存在性，再独立核三个 u128 父子和。
pub(super) fn project(
    required: [Option<u64>; 3],
    held: [Option<u64>; 3],
    called: [Option<u64>; 7],
) -> Option<u64> {
    for value in required { value?; }
    let hl = u128::from(held[0]?);
    let hq = u128::from(held[1]?);
    let hc = u128::from(held[2]?);
    let cn = u128::from(called[0]?);
    let qm = u128::from(called[1]?);
    let krt = u128::from(called[2]?);
    let qr = u128::from(called[3]?);
    let qv = u128::from(called[4]?);
    let add = u128::from(called[5]?);
    let error = u128::from(called[6]?);
    let qc = hc + add.max(error);
    let ql = hl + cn;
    if qc > u64::MAX as u128 || ql > u64::MAX as u128 { return None; }
    let qq = hq + qm.max(krt).max(qr).max(qv).max(qc).max(add).max(error);
    if qq > u64::MAX as u128 { return None; }
    Some(ql.max(qq) as u64)
}
