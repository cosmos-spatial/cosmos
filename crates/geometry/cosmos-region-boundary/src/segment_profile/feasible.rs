use super::{ClearanceRule, Exact, Parameter};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

fn failure(rule: ClearanceRule, value: Ordering) -> u8 {
    u8::from(match rule {
        ClearanceRule::AtLeast => value == Less,
        ClearanceRule::StrictlyGreater => value != Greater,
    })
}

fn replace(count: u32, old: u8, new: u8) -> Result<u32> {
    count.checked_sub(u32::from(old)).and_then(|x| x.checked_add(u32::from(new))).ok_or_else(rejected)
}

/// @brief 单次前向扫描同一参数上的所有规则。每组从左开区间同时派生点和右侧状态。
/// @pre groups 来自原图只读迭代，每项为有无后继和原编号、点、右侧的变动行。规则按原序号一一对应，cells=2H−1。奇数单元表示开区间，偶数表示点。
/// @post 冻结极大连续真段的首末单元号，尚须独立核验。失败归还全部暂存。
/// @complexity H 组、N 个目标、K 次变化。O(N+H+K) 时间和 O(N+H) 额外空间。
pub fn build_feasible<'l, I: Iterator<Item = (u32, Ordering, Option<Ordering>)>>(
    groups: impl Iterator<Item = (bool, I)>, rules: &[ClearanceRule], cells: usize, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    observe(cancel)?;
    let mut active = BudgetedScratch::try_allocate_filled(ledger, rules.len(), 0u8, cancel)?;
    let mut flags = BudgetedScratch::try_allocate(ledger, cells)?;
    let mut incoming = 0u32;
    let mut runs = 0u64;
    for (has_after, changes) in groups {
        observe(cancel)?;
        let mut point = incoming;
        let mut right = incoming;
        for (id, at, after) in changes {
            observe(cancel)?;
            let i = id as usize;
            let old = active.as_mut_slice().get_mut(i).ok_or_else(rejected)?;
            let rule = *rules.get(i).ok_or_else(rejected)?;
            point = replace(point, *old, failure(rule, at))?;
            let next = after.map_or(0, |v| failure(rule, v));
            right = replace(right, *old, next)?;
            *old = next;
        }
        for count in [Some(point), has_after.then_some(right)].into_iter().flatten() {
            if count == 0 && flags.as_slice().last() != Some(&1) {
                runs = runs.checked_add(1).ok_or_else(capacity_error)?;
            }
            flags.push(u8::from(count == 0))?;
        }
        incoming = right;
    }
    require(incoming == 0 && flags.as_slice().len() == cells)?;
    drop(active);
    freeze_runs(flags, runs, ledger, cancel)
}

/// 仅复用连续单元的存储格式。独立检查端逐单元核对内容和最大性。
pub(super) fn freeze_runs<'l>(
    flags: BudgetedScratch<'l, u8>, runs: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let layout = BufferLayout::for_capacity(runs.checked_mul(2).ok_or_else(capacity_error)?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        let values = flags.as_slice();
        for (i, &valid) in values.iter().enumerate() {
            observe(cancel)?;
            if valid == 0 { continue; }
            if i == 0 || values[i - 1] == 0 { loan.append(i as u64)?; }
            if values.get(i + 1) != Some(&1) { loan.append(i as u64)?; }
        }
    }
    buffer.freeze(layout.capacity()).map_err(|(err, _)| err)
}

/// 在正分母的等分域上求首个越过边界的候选编号。比较区独占，至多 33 次精确比较。
/// 端点来自已核验的单对结果。容量和取消错误由调用方处理，返回值尚未签发。
// 首个 k/q 大于端点（含等号时为大于等于）的 k。q+1 是独立的 u64 哨兵，绝不传给比较器。
pub fn first_step(
    endpoint: Parameter, include_equal: bool, q: u32, work: &mut Exact<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<u64> {
    if q == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let mut low = 0;
    let mut high = u64::from(q) + 1;
    while low < high {
        observe(cancel)?;
        let k = low + (high - low) / 2;
        let order = work.compare(endpoint, Parameter::ratio(k.into(), q.into()))?;
        if order == Less || (include_equal && order == Equal) {
            high = k;
        } else {
            low = k + 1;
        }
    }
    Ok(low)
}

pub(super) fn capacity_error() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
pub(super) fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }
pub(super) fn require(ok: bool) -> Result<()> { if ok { Ok(()) } else { Err(rejected()) } }
pub(super) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
