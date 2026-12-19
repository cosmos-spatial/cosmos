//! 首个动态目录准入前先覆盖全部只读输入，准备账关闭后按实际并集建执行账。
use super::{Group, Input, RegionCoverage, fixed_control};
use crate::error::{capacity_error, observe, require};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

type Span = [usize; 2];
const SLOTS: usize = 128;

pub(in crate::algebraic::general) fn budget<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, cancel: CancellationToken<'_>,
    input_bytes: u64, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    let local = size_of::<(
        [ResourceLedger; 3], [Input<'_>; 12], [Group<'_>; 8], [RegionCoverage; 8],
        [Span; SLOTS], [Span; 40], [BudgetedScratch<'_, Span>; 3],
        [BudgetedScratch<'_, (Input<'_>, usize)>; 3], [BudgetedScratch<'_, Group<'_>>; 6],
        [BudgetedScratch<'_, usize>; 6], [BudgetedScratch<'_, i64>; 6],
        [CancellationToken<'_>; 10], [Result<()>; 8], [usize; 96], [u64; 32],
    )>() as u64;
    let iterators = (size_of_val(&inputs) as u64).checked_mul(10).ok_or_else(capacity_error)?;
    let fixed = fixed_control(outer)?.checked_add(local).and_then(|v| v.checked_add(iterators))
        .ok_or_else(capacity_error)?;
    let base = input_bytes.checked_add(cancel.borrowed_state_bytes() as u64).ok_or_else(capacity_error)?;
    let available = limit.checked_sub(fixed).and_then(|n| n.checked_sub(base)).ok_or_else(exceeded)?;
    let actual = measure(inputs, cancel, base, fixed, limit, available)?;
    ResourceLedger::new(base.checked_add(actual).ok_or_else(capacity_error)?, fixed, limit, limit)
}

fn object<T>(value: &T) -> Result<Span> {
    let start = core::ptr::from_ref(value).addr();
    Ok([start, start.checked_add(size_of::<T>()).ok_or_else(capacity_error)?])
}

fn visit<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>>, cancel: CancellationToken<'_>,
    mut take: impl FnMut(Span) -> Result<()>,
) -> Result<()> {
    let count = inputs.len();
    let mut seen = 0usize;
    for input in inputs {
        observe(cancel)?;
        require(seen < count)?;
        seen += 1;
        let spans = match input {
            Input::Legacy(owner) => {
                let [a, b] = owner.borrowed_allocation_ranges()?;
                [object(owner)?, a, b, [0; 2], [0; 2]]
            }
            Input::Algebraic(owner) => {
                let [a, b, c, d] = owner.borrowed_allocation_ranges()?;
                [object(owner)?, a, b, c, d]
            }
        };
        for [start, end] in spans {
            require(start <= end)?;
            if start < end { take([start, end])?; }
        }
    }
    require(seen == count)
}

/// 裸和仅用于判断能否安全申请排序目录，不能据此拒绝含别名的合法请求。
fn measure<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, cancel: CancellationToken<'_>,
    base: u64, fixed: u64, limit: u64, available: u64,
) -> Result<u64> {
    let mut upper = 0u64;
    let mut count = 0usize;
    visit(inputs.clone(), cancel, |[start, end]| {
        upper = upper.saturating_add((end - start) as u64);
        count = count.checked_add(1).ok_or_else(capacity_error)?;
        Ok(())
    })?;
    if count == 0 { return Ok(0); }
    let directory = cosmos_memory::typed_scratch_allocation_bytes::<Span>(count)?;
    if upper.checked_add(directory).is_none_or(|n| n > available) {
        return bounded(inputs, cancel, available);
    }
    let prep = ResourceLedger::new(base.checked_add(upper).ok_or_else(capacity_error)?, fixed, limit, limit)?;
    let result = (|| {
        let mut spans = BudgetedScratch::try_allocate(&prep, count)?;
        visit(inputs, cancel, |span| spans.push(span))?;
        require(spans.as_slice().len() == count)?;
        try_sort(spans.as_mut_slice(), |a, b| { observe(cancel)?; Ok(a.cmp(b)) })?;
        let mut union = Union::default();
        for &span in spans.as_slice() {
            observe(cancel)?;
            union.add(span)?;
        }
        require(union.bytes <= upper)?;
        Ok(union.bytes)
    })();
    prep.seal()?;
    result
}

#[derive(Default)]
struct Union {
    end: usize,
    bytes: u64,
}

impl Union {
    fn add(&mut self, [start, end]: Span) -> Result<()> {
        let extra = end.saturating_sub(start.max(self.end));
        self.bytes = self.bytes.checked_add(extra as u64).ok_or_else(capacity_error)?;
        self.end = end.max(self.end);
        Ok(())
    }
}

/// @brief 每轮挑选上个截止区间之后最小的至多 128 个不同区间，跨批保留已覆盖右端。
/// @complexity N 份输入、U 个不同非空区间，访问 O(N·ceil((U+1)/128)) 次，定容无申请。
fn bounded<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, cancel: CancellationToken<'_>, limit: u64,
) -> Result<u64> {
    let mut union = Union::default();
    let mut last = None;
    let mut slots = [[0; 2]; SLOTS];
    loop {
        let mut len = 0;
        visit(inputs.clone(), cancel, |span| {
            if last.is_some_and(|key| key >= span) || (len == SLOTS && span >= slots[len - 1]) {
                return Ok(());
            }
            if let Err(i) = slots[..len].binary_search(&span) {
                len = (len + 1).min(SLOTS);
                slots.copy_within(i..len - 1, i + 1);
                slots[i] = span;
            }
            Ok(())
        })?;
        for &span in &slots[..len] {
            observe(cancel)?;
            union.add(span)?;
            if union.bytes > limit { return Err(exceeded()); }
            last = Some(span);
        }
        if len < SLOTS { return Ok(union.bytes); }
    }
}

fn exceeded() -> Error { Error::new(ErrorCode::BudgetExceeded) }
