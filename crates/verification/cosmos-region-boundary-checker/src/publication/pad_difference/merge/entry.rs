use super::{encode, maps::Maps, verify, super::super::{
    PreparedRegion, encode::Writer, payload::Payload, separate::{compare::Keys, directory::Merge}, shape::Shape,
}};
use crate::error::{capacity_error, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use core::mem::size_of;

/// @brief 从严格处理和局部通用两份真实子结果归并一个最终未提交结果。
/// @pre 子结果只由本次扣钻计划的互斥左祖壳产生，闭包严格分离。各祖壳为无孔
/// Jordan 域，任一子结果的有界孔落在同侧的祖壳内，另一侧无法进入该孔。
/// @post 只有无界外部分量合并。借用两个未提交结果，冻结后独立重读新载荷。
/// @complexity N 个子记录、J 个成员、L 个幅值字。O(N+J+L) 字访问或比较及 O(N+L) 空间。
pub(in crate::publication::pad_difference) fn prepare<'l>(
    [left, local]: [&PreparedRegion<'_>; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let sources = [left, local].map(|region| Payload { shape: region.shape, words: region.words.as_slice() });
    let [a, b] = sources.each_ref().map(|s| s.shape);
    let add = |x: usize, y: usize| x.checked_add(y).ok_or_else(capacity_error);
    let components = b.components.checked_sub(1).ok_or_else(crate::error::rejected)?;
    let shape = Shape::from_counts(add(a.points, b.points)?, add(a.edges, b.edges)?,
        add(a.walks, b.walks)?, add(a.components, components)?)?;
    let mut keys = Keys::new(&sources, ledger, cancel)?;
    let maps = Maps::build(&sources, &mut keys, ledger, cancel)?;
    let words = encode::encode(&sources, &maps, shape, None, cancel)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel)?;
        let output = loan.as_mut_slice();
        require(encode::encode(&sources, &maps, shape, Some(output), cancel)? == words)?;
        before_freeze(output);
    }
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    let result = Payload { shape, words: frozen.as_slice() };
    verify::verify(&result, &sources, &maps, &mut keys, cancel)?;
    drop(maps);
    drop(keys);
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion { shape, words })
}

pub(in crate::publication::pad_difference) fn control_bytes() -> u64 {
    size_of::<(
        [Maps<'_>; 4], [Merge<'_>; 8], [Payload<'_>; 10], [Shape; 6], [Writer<'_, '_>; 4],
        [BudgetedBuffer<'_, u32, Building>; 3], [BudgetedBuffer<'_, u32, Frozen>; 3],
        [PreparedRegion<'_>; 6], [Result<PreparedRegion<'_>>; 4], [CancellationToken<'_>; 12], [usize; 128],
    )>() as u64
}
