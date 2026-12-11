//! 已发布区域与矩形的精确水平窗口策略。冻结后从两份实际输入独立核验。

#[path = "window/adapter.rs"]
mod adapter;
#[path = "window/check.rs"]
mod check;
#[path = "window/layout.rs"]
pub(super) mod layout;
#[path = "window/source.rs"]
pub(super) mod source;

use super::PreparedRegion;
use crate::{PublishedRegion, error::{capacity_error, observe, rejected}, publication::{payload::Payload, shape::Shape}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_region_boundary::window_clip::{WindowCounts, plan_window_clip};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

/// @brief 在同一调用账目内构造、冻结并独立核验水平窗口求交的精确结果。
/// @pre 调用方只借两份已发布的区域，账目已登记输入与固定控制。
/// @return 资格不足返回 None，选路后的任何错误原传。Some 仍需同次提交。
/// @complexity N 为源边数，M 为成品边数，L 为实际写入的幅值字数。时间及受控空间 O(N+M+L)。
/// @thread_safety 仅借不可变输入，暂存和载荷归本调用独占。
pub(crate) fn prepare<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    let [a, b] = [adapter::View::new(inputs[0])?, adapter::View::new(inputs[1])?];
    let Some(plan) = plan_window_clip([&a, &b], cancel)? else { return Ok(None); };
    let WindowCounts { points, edges, walks, components } = plan.counts()?;
    let shape = Shape::from_counts(points, edges, walks, components)?;
    let (owner, width) = {
        let [cap_count, order_count] = plan.scratch_counts();
        let mut caps = slots(ledger, cap_count, cancel)?;
        let mut order = slots(ledger, order_count, cancel)?;
        let candidate = plan.build(caps.as_mut_slice(), order.as_mut_slice(), cancel)?;
        let words = layout::encode(inputs, &candidate, shape, None, cancel)?;
        let capacity = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| capacity_error())?)?;
        let mut owner = BudgetedBuffer::try_allocate(ledger, capacity)?;
        {
            let mut loan = owner.loan();
            loan.fill_to(words, 0, cancel)?;
            let output = loan.as_mut_slice();
            if layout::encode(inputs, &candidate, shape, Some(output), cancel)? != words { return Err(rejected()); }
            before_freeze(output);
        }
        (owner, words)
    };
    let frozen = owner.freeze(width).map_err(|(error, _owner)| error)?;
    check::verify(inputs, plan.rectangle_input(), &Payload { shape, words: frozen.as_slice() }, ledger, cancel)?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(Some(PreparedRegion { words, shape }))
}

fn slots<'l, T: Default>(ledger: &'l ResourceLedger, len: usize, cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, T>> {
    observe(cancel)?;
    let mut result = BudgetedScratch::try_allocate(ledger, len)?;
    for _ in 0..len {
        observe(cancel)?;
        result.push(T::default())?;
    }
    Ok(result)
}

pub(crate) use layout::control_bytes;
