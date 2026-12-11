use super::{
    circle::Circle, directory::Directory, merge, open_rings, order::Order, plan::{LocalDomain, Plan},
    shells::{Shell, Shells}, slots::add, verify, write,
    super::{PreparedRegion, PublishedRegion, encode::Writer, payload::Payload, separate::compare, shape::Shape},
};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// @brief 尝试直接冻结圆形左壳扣右钻的精确规范边界。
/// @pre 来源为同一坐标系的不可变已发布区域，账目由调用独占。
/// @post 确证左壳直接保留或移除，严格内含右壳逆向成孔。未决子域只运行一次
/// 通用差集，与互离的直接子结果归并。提交前读取冻结载荷核验新编号和拓扑。
/// @return 资格不足返回 None，预算、取消、写入及独立核验错误直接传播。
/// @complexity N 个源记录、K 个窗口访问、L 个结果幅值字。O(N log(N+1)+K+L) 次
/// 比较或字访问，O(N+L) 空间。精确键比较的多字成本由输入实际位宽决定。
pub(crate) fn prepare<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    solve_local: impl FnOnce(&LocalDomain<'_, '_, 'l>) -> Result<PreparedRegion<'l>>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    observe(cancel)?;
    if core::ptr::eq(inputs[0], inputs[1]) { return Ok(None); }
    let Some(plan) = Plan::certify(inputs, ledger, cancel)? else { return Ok(None); };
    let sources = inputs.map(PublishedRegion::payload);
    if let Some(domain) = plan.local() {
        let local = match open_rings::prepare(&domain, &plan.layers, cancel, |_| {})? {
            Some(result) => result,
            None => solve_local(&domain)?,
        };
        let strict = prepare_strict(&sources, &plan, ledger, cancel, |_| {})?;
        merge::prepare([&strict, &local], ledger, cancel, before_freeze).map(Some)
    } else {
        prepare_strict(&sources, &plan, ledger, cancel, before_freeze).map(Some)
    }
}

fn prepare_strict<'l>(
    sources: &[Payload<'_>; 2], plan: &Plan<'_, '_>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>, before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let walks = add(plan.materials, plan.holes)?;
    let edges = walks.checked_mul(2).ok_or_else(capacity_error)?;
    let shape = Shape::from_counts(edges, edges, walks, add(walks, 1)?)?;
    let mut keys = compare::Keys::new(sources, ledger, cancel)?;
    let maps = Directory::build(sources, plan, shape, &mut keys, ledger, cancel)?;
    let words = write::encode(sources, plan, &maps, shape, None, cancel)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(words as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(words, 0, cancel)?;
        let target = loan.as_mut_slice();
        require(write::encode(sources, plan, &maps, shape, Some(target), cancel)? == words)?;
        before_freeze(target);
    }
    let frozen = owner.freeze(words).map_err(|(error, _)| error)?;
    let result = Payload { shape, words: frozen.as_slice() };
    verify::check(&result, sources, plan, &maps, &mut keys, cancel)?;
    drop(maps);
    drop(keys);
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion { shape, words })
}

pub(crate) fn control_bytes() -> Result<u64> {
    let local = size_of::<(
        [Plan<'_, '_>; 4], [Shells<'_>; 6], [Shell; 8], [Circle; 12], [Directory<'_>; 4], [Order<'_>; 8],
        [BudgetedScratch<'_, usize>; 16], [BudgetedScratch<'_, Shell>; 4], [BudgetedScratch<'_, [usize; 2]>; 4],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4], [BufferLayout<u32>; 8],
        [PreparedRegion<'_>; 4], [cosmos_runtime::PreparedResult<'_, u32>; 4], [Result<Option<PreparedRegion<'_>>>; 4],
        [Payload<'_>; 12], [Shape; 8], [Writer<'_, '_>; 5], [usize; 128], [i128; 64], [CancellationToken<'_>; 16],
    )>() as u64;
    [
        local.max(merge::control_bytes()).max(open_rings::control_bytes()), compare::control_bytes(),
        cosmos_runtime::shared_result_control_cost::<u32>()?,
        cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?,
    ].into_iter().try_fold(0, |a: u64, b| a.checked_add(b).ok_or_else(capacity_error))
}

pub(crate) fn local_control_bytes() -> u64 {
    size_of::<(
        [Plan<'_, '_>; 2], [LocalDomain<'_, '_, '_>; 4], [Payload<'_>; 4], [PreparedRegion<'_>; 5],
        [Result<Option<PreparedRegion<'_>>>; 3], [[&PublishedRegion; 2]; 4], [CancellationToken<'_>; 6], [usize; 24],
    )>() as u64
}
