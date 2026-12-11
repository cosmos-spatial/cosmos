//! 独立u128参考按原四张业务表重建执行槽；不调用生产inputs/aggregate/query。

use core::mem::size_of;
use cosmos_foundation::{Error, Result};

pub(super) struct Reference {
    pub slots: [(&'static str, u128); 16],
    pub parent: u128,
    pub total: u128,
}

fn s<T>() -> u128 { size_of::<T>() as u128 }

pub(super) fn build(two_buffer: u64, attach: u64, read: u64) -> Reference {
    type Pair = (u64, u64);
    // 从prepare/finish/share/最终sum的实际表分别建立；最后表仅三次费用调用。
    let pair_expressions = [21_u128, 18, 14, 6].into_iter()
        .map(|count| count * s::<Pair>()).sum();
    let successful_integers = [21_u128, 18, 14, 6].into_iter()
        .map(|count| count * (s::<u64>() + s::<u64>())).sum();
    let complete_cost_results = [21_u128, 18, 14, 3].into_iter()
        .map(|count| count * s::<Result<u64>>()).sum();
    let slots = [
        ("prepare_array", s::<[Pair; 21]>()), ("finish_array", s::<[Pair; 18]>()),
        ("share_array", s::<[Pair; 14]>()), ("final_array", s::<[Pair; 6]>()),
        ("pair_expressions", pair_expressions), ("successful_integers", successful_integers),
        ("complete_cost_results", complete_cost_results),
        ("prepare_array_reference", s::<&[Pair; 21]>()), ("finish_array_reference", s::<&[Pair; 18]>()),
        ("share_array_reference", s::<&[Pair; 14]>()), ("final_array_reference", s::<&[Pair; 6]>()),
        ("sum_slice_references", s::<&[Pair]>() + s::<&[Pair]>() + s::<&[Pair]>() + s::<&[Pair]>()),
        ("complete_sum_results", s::<Result<u64>>() + s::<Result<u64>>() + s::<Result<u64>>() + s::<Result<u64>>()),
        ("named_group_values", s::<u64>() + s::<u64>() + s::<u64>()),
        ("complete_return", s::<Result<u64>>()), ("propagated_error", s::<Error>()),
    ];
    let parent = slots.iter().map(|(_, value)| *value).try_fold(0_u128, u128::checked_add).unwrap();
    // 两项Memory值作为已独立验过的具名依赖；不以新Runtime公式求expected。
    let child = [u128::from(two_buffer), u128::from(attach), u128::from(read)].into_iter().max().unwrap();
    let total = parent.checked_add(child).unwrap();
    Reference { slots, parent, total }
}
