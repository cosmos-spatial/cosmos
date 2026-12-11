use crate::{
    error::{cancel_at, capacity_error, observe},
    region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_triangulation_checker::CdtInput;
use core::mem::{size_of, size_of_val};

type Range = [usize; 2];
const INLINE: usize = 8;

/// @brief 求原借用地址范围的实际并集，供后续几何账目使用。
/// @note 小表使用已计费固定槽。大表持有全原借用的保守上界，再锁定地址表的实际容量。
/// 同一孔目录或原外环的确证别名可预先归并，其他部分重合由最终排序准确合并。
/// @complexity R 为原环及目录出现数，两次线性扫描及 O(R log R) 排序。大表额外 O(R) 槽。
/// 准备结束即归还地址表，然后开始几何执行。
pub(in crate::region_boolean::polygon_sum) fn borrowed(
    inputs: [Option<CdtInput<'_>>; 2],
    cancel: CancellationToken<'_>,
    outer: u64,
) -> Result<u64> {
    measure(inputs, cancel, outer, WORKING_SET_LIMIT, |_| {})
}

fn measure(
    inputs: [Option<CdtInput<'_>>; 2],
    cancel: CancellationToken<'_>,
    outer: u64,
    limit: u64,
    before_merge: impl FnOnce(&ResourceLedger),
) -> Result<u64> {
    attempt(inputs, cancel, outer, limit, before_merge)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))
}

fn attempt(
    inputs: [Option<CdtInput<'_>>; 2],
    cancel: CancellationToken<'_>,
    outer: u64,
    limit: u64,
    before_merge: impl FnOnce(&ResourceLedger),
) -> Result<u64> {
    observe(cancel)?;
    let fixed = outer
        .checked_add(preparation_control())
        .ok_or_else(capacity_error)?;
    let plan = Plan::new(inputs, cancel)?;
    let mut inline = [[0, 0]; INLINE];
    let mut count = 0;
    let mut upper = 0usize;
    plan.visit(cancel, |range| {
        if let Some(slot) = inline.get_mut(count) {
            *slot = range;
        }
        count += 1;
        upper = upper
            .checked_add(range[1] - range[0])
            .ok_or_else(capacity_error)?;
        Ok(())
    })?;
    if count <= INLINE {
        let exact = union(&mut inline[..count], cancel)?;
        let ledger = ResourceLedger::new(exact, fixed, limit, limit)?;
        before_merge(&ledger);
        ledger.seal()?;
        observe(cancel)?;
        return Ok(exact);
    }
    let ledger = ResourceLedger::new(upper as u64, fixed, limit, limit)?;
    let result = (|| {
        let mut ranges = BudgetedScratch::try_allocate(&ledger, count)?;
        before_merge(&ledger);
        plan.visit(cancel, |range| ranges.push(range))?;
        union(ranges.as_mut_slice(), cancel)
    })();
    ledger.seal()?;
    result
}

struct Plan<'a> {
    inputs: [Option<CdtInput<'a>>; 2],
    roots: [Range; 4],
    first_directory: Range,
    same_hole_ranges: bool,
}

impl<'a> Plan<'a> {
    fn new(inputs: [Option<CdtInput<'a>>; 2], cancel: CancellationToken<'_>) -> Result<Self> {
        let directories =
            inputs.map(|operand| operand.map_or([0, 0], |input| address(input.holes)));
        let points = inputs.map(|operand| operand.map_or([0, 0], |input| address(input.outer)));
        let [a, b] = merge_pair(directories);
        let [c, d] = merge_pair(points);
        let same_hole_ranges = match inputs {
            [Some(left), Some(right)] => holes_alias(left, right, cancel)?,
            _ => false,
        };
        Ok(Self {
            inputs,
            roots: [a, b, c, d],
            first_directory: directories[0],
            same_hole_ranges,
        })
    }

    fn visit(
        &self,
        cancel: CancellationToken<'_>,
        mut consume: impl FnMut(Range) -> Result<()>,
    ) -> Result<()> {
        observe(cancel)?;
        for range in self.roots {
            if range[0] != range[1] {
                consume(range)?;
            }
        }
        for (i, operand) in self.inputs.iter().enumerate() {
            let Some(input) = operand else {
                continue;
            };
            if i == 1 && self.same_hole_ranges {
                break;
            }
            for hole in input.holes {
                observe(cancel)?;
                // 孔描述符与第一目录共用同一存储时，其不可变目标首轮已计入。
                let descriptor = core::ptr::from_ref(hole).addr();
                let shared = i == 1 && same_directory_element(self.first_directory, descriptor);
                if !shared && !hole.is_empty() {
                    consume(address(hole))?;
                }
            }
        }
        Ok(())
    }
}

fn same_directory_element([start, end]: Range, address: usize) -> bool {
    let width = size_of::<&[Point]>();
    // 只对齐到指针字不足以证明同一个胖指针；两个机器字须恰为第一目录的完整元素。
    address.checked_sub(start).is_some_and(|offset| offset % width == 0)
        && address.checked_add(width).is_some_and(|last| last <= end)
}

fn holes_alias(a: CdtInput<'_>, b: CdtInput<'_>, cancel: CancellationToken<'_>) -> Result<bool> {
    if core::ptr::eq(a.holes, b.holes) {
        return Ok(true);
    }
    if a.holes.len() != b.holes.len() {
        return Ok(false);
    }
    for (&x, &y) in a.holes.iter().zip(b.holes) {
        observe(cancel)?;
        if !core::ptr::eq(x, y) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn address<T>(slice: &[T]) -> Range {
    if slice.is_empty() {
        return [0, 0];
    }
    let lo = slice.as_ptr().addr();
    // 有效 Rust 切片的实际存储地址范围不回绕。地址只用于计量。
    [lo, lo + size_of_val(slice)]
}

fn merge_pair([a, b]: [Range; 2]) -> [Range; 2] {
    let [a, b] = if a <= b { [a, b] } else { [b, a] };
    if b[0] <= a[1] {
        [[a[0], a[1].max(b[1])], [0, 0]]
    } else {
        [a, b]
    }
}

fn union(ranges: &mut [Range], cancel: CancellationToken<'_>) -> Result<u64> {
    cosmos_intersection::try_sort(ranges, |a, b| {
        observe(cancel)?;
        Ok(a.cmp(b))
    })?;
    let mut end = 0;
    let mut bytes = 0usize;
    for &[lo, hi] in ranges.iter() {
        observe(cancel)?;
        bytes = bytes
            .checked_add(hi.saturating_sub(lo.max(end)))
            .ok_or_else(capacity_error)?;
        end = end.max(hi);
    }
    Ok(bytes as u64)
}

fn preparation_control() -> u64 {
    size_of::<(
        [Option<CdtInput<'_>>; 14],
        [Plan<'_>; 3],
        [BudgetedScratch<'_, Range>; 3],
        [Range; INLINE + 14],
        [ResourceLedger; 3],
        [usize; 40],
        [CancellationToken<'_>; 12],
    )>() as u64
}

#[cfg(test)]
mod tests;
