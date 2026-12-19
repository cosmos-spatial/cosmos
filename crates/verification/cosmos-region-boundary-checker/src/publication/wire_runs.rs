//! 单条有向轮廓上材料位置的极大连通部分。
use super::{visit_input::VisitInput, wire_runs_check};
use crate::{
    PublishedWireSourceOrder, PublishedWireVisitReport, WireLengthScope as Scope, WireSourceSpan, WireSourceVisit,
    error::{cancel_at, capacity_error, observe, observe_at, rejected, require}, region_boolean::WORKING_SET_LIMIT,
};
use core::{mem::size_of, ops::Range};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::ContourClosure;
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, SharedBuffer};
use cosmos_runtime::{
    BudgetedBuffer, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost,
};

pub(super) struct Query<'a> {
    pub(super) order: VisitInput<'a>,
    pub(super) scope: Scope,
    pub(super) rows: Range<usize>,
    pub(super) closed: bool,
    pub(super) cells: usize,
}

impl<'a> Query<'a> {
    pub(super) fn new(
        order: impl Into<VisitInput<'a>>, contour: usize, scope: Scope, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let invalid = || Error {
            code: ErrorCode::ResultIndexOutOfRange, stage: Some(ErrorStage::InputValidation), input_index: None,
        };
        let order = order.into();
        let (ids, closure) = order.contour(contour)?.ok_or_else(invalid)?;
        if !order.valid(scope) { return Err(invalid()); }
        require(!ids.is_empty())?;
        let first = order.source_range(ids.start).ok_or_else(rejected)?.start;
        let last = ids.end.checked_sub(1).ok_or_else(rejected)?;
        let end = order.source_range(last).ok_or_else(rejected)?.end;
        require(first < end && end <= order.len())?;
        let closed = matches!(closure, ContourClosure::Closed);
        let cells = (end-first).checked_mul(2).and_then(|n| n.checked_add(usize::from(!closed)))
            .ok_or_else(capacity_error)?;
        Ok(Self { order, scope, rows: first..end, closed, cells })
    }
}

/// 本轮廓的一次经过在连续部分目录中的归属。未入选的位置为 None。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireRunMembership {
    /// 行起点所属的结果号。
    pub start: Option<usize>,
    /// 行开部所属的结果号。
    pub span: Option<usize>,
    /// 行终点所属的结果号。
    pub end: Option<usize>,
}

/// 绑定原始有向经过表。每对位置号表示一个包含首尾的极大串。
pub struct PublishedWireSourceRuns<'a> {
    query: Query<'a>,
    words: Option<SharedBuffer<u64>>,
}

impl PublishedWireSourceRuns<'_> {
    pub fn len(&self) -> usize { self.words.as_ref().map_or(0, |w| w.as_slice().len()/2) }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn rows(&self) -> Range<usize> { self.query.rows.clone() }
    pub fn is_closed(&self) -> bool { self.query.closed }

    pub(super) fn order(&self) -> VisitInput<'_> { self.query.order }

    /// 目录独占的动态驻留，含共享控制。借用的报告或原表由调用方另行持有。
    pub fn allocation_bytes(&self) -> u64 {
        self.words.as_ref().map_or(0, |words| words.allocation_bytes())
    }

    pub(crate) fn borrowed_bytes(&self) -> Result<u64> {
        self.query.order.borrowed_bytes()?.checked_add(size_of::<Self>() as u64)
            .and_then(|bytes| bytes.checked_add(self.allocation_bytes())).ok_or_else(capacity_error)
    }

    /// 先处理唯一可能跨缝的首项，其余位置对按起点严格递增且互斥。
    fn member(&self, cell: usize) -> Option<usize> {
        let [a,b] = self.cells(0)?;
        if a > b && (cell >= a || cell <= b) { return Some(0); }
        let skip = usize::from(a > b);
        let (mut lo,mut hi) = (skip,self.len());
        while lo < hi {
            let mid = lo + (hi-lo)/2;
            if self.cells(mid)?[0] <= cell { lo = mid+1; } else { hi = mid; }
        }
        if lo == skip { return None; }
        let index = lo-1;
        (cell <= self.cells(index)?[1]).then_some(index)
    }

    /// @brief 从全局经过行号反查起点、开部和终点所属的连续部分。
    /// @post 外层 None 表示行不在此轮廓内。闭合末端仅指向本轮廓起点。
    /// @complexity R 个结果，三次 O(log(R+1)) 查找，常数空间。只读无分配。
    pub fn membership(&self, row: usize) -> Option<WireRunMembership> {
        if !self.query.rows.contains(&row) { return None; }
        let start = (row - self.query.rows.start).checked_mul(2)?;
        let end = if start+2 == self.query.cells { 0 } else { start+2 };
        Some(WireRunMembership {
            start: self.member(start), span: self.member(start+1), end: self.member(end),
        })
    }

    /// 此项按经过顺序对应的正长行范围。孤点返回两个空范围，跨缝后半可为空。
    /// 串中恰好每个奇数位置占一行，两个端点的包含位不改变行范围。
    pub fn row_ranges(&self, i: usize) -> Option<[Range<usize>;2]> {
        let [a,b] = self.cells(i)?;
        let rows = &self.query.rows;
        let start = rows.start.checked_add(a/2)?;
        let end = rows.start.checked_add(b.div_ceil(2))?;
        Some(if a > b {
            [start..rows.end, rows.start..end]
        } else {
            [start..end, rows.end..rows.end]
        })
    }

    /// 位置号相对本轮廓。偶数为点，奇数为开部，首号大于末号只用于跨缝。
    pub fn cells(&self, i: usize) -> Option<[usize;2]> {
        if i >= self.len() { return None; }
        let w = self.words.as_ref()?.as_slice();
        Some([w[2*i] as usize, w[2*i+1] as usize])
    }
}

impl PublishedWireSourceOrder<'_> {
    /// @brief 求本轮廓命中指定位置的原像分量。
    /// @pre outer 覆盖 SDK 控制和借用差额。仅依据线集声明判断是否闭合。
    /// @post 经实际目录覆盖与极大性核验，取消或失败不交付部分结果。
    /// @complexity 一次来源查询，线性次有向行读取。每个分量两个字，无逐位置暂存。
    /// @thread_safety 同步只读借用已发布经过目录。
    pub fn runs(
        &self, contour: usize, scope: Scope, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<PublishedWireSourceRuns<'_>> {
        runs(self.into(), contour, scope, cancel, outer)
    }
}

impl PublishedWireVisitReport {
    /// @brief 在本报告声明的轮廓上提取极大连续部分。只借用本次报告。
    /// @pre outer 覆盖包装和调用控制，报告与取消状态由本层计入。
    /// @post 保留孤点与真实接缝，核验覆盖和极大性后才交付。失败无部分目录。
    /// @complexity N 行、J 条声明、R 项，O(N log(J+1)) 时间，O(R) 输出，常数额外空间。
    /// @thread_safety 同步只读，目录不能比报告存活更久。
    pub fn runs(
        &self, contour: usize, scope: Scope, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<PublishedWireSourceRuns<'_>> {
        runs(self.into(), contour, scope, cancel, outer)
    }
}

fn runs<'a>(
    input: VisitInput<'a>, contour: usize, scope: Scope, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedWireSourceRuns<'a>> {
    let query = Query::new(input, contour, scope, cancel)?;
    let ledger = budget(&query, cancel, outer, WORKING_SET_LIMIT)?;
    execute(query, cancel, &ledger, || {})
}

pub(super) fn budget(query: &Query<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = query.order.borrowed_bytes()?.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(capacity_error)?;
    let local = size_of::<(
        [Result<Query<'_>>; 5], [Result<PublishedWireSourceRuns<'_>>; 5], [Result<ResourceLedger>; 3],
        [Result<Option<PreparedResult<'_,u64>>>; 5], [BudgetedBuffer<'_,u64,Building>; 3],
        [BudgetedBuffer<'_,u64,Frozen>; 3], [LoanBuffer<'_,u64>; 3], [Range<usize>; 14],
        [VisitInput<'_>; 6], [Result<Option<(Range<usize>, ContourClosure)>>; 3],
        [Option<WireSourceVisit<'_>>; 5], [Option<WireSourceSpan<'_>>; 5], [Scope; 8],
        [&[u32]; 20], [&[u64]; 14], [usize; 150], [u64; 44], [u32; 32], [CancellationToken<'_>; 14],
    )>() as u64;
    let fixed = [local,resource_entry_control_cost::<u64>()?,shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(outer, |a,n| a.checked_add(n).ok_or_else(capacity_error))?;
    ResourceLedger::new(borrowed, fixed, limit, limit)
}

pub(super) fn execute<'a>(
    query: Query<'a>, cancel: CancellationToken<'_>, ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedWireSourceRuns<'a>> {
    let outcome = prepare(&query, cancel, ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = if let Some(owner) = pending {
            Some(owner.finish_for_return().map_err(|(e,_)| e)?)
        } else {
            ledger.seal()?;
            None
        };
        Ok(PublishedWireSourceRuns { query, words })
    });
    if outcome.is_err() { ledger.seal()?; }
    outcome
}

fn prepare<'l>(
    query: &Query<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u64>>> {
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let pending = build(query, cancel, ledger).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    let words = pending.as_ref().map_or(&[][..], |p| p.as_slice());
    wire_runs_check::check(query, words, cancel).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    Ok(pending)
}

/// 仅用起点和开部构造，开放末尾另读一次终点。扫描按每行推进，接点不会在两侧重复。
fn scan(
    q: &Query<'_>, cancel: CancellationToken<'_>, mut emit: impl FnMut(usize,usize) -> Result<()>,
) -> Result<()> {
    let mut start = None;
    let mut visit = |cell,hit| -> Result<()> {
        if q.scope.includes(hit) {
            if start.is_none() { start = Some(cell); }
        } else if let Some(head) = start.take() {
            emit(head, cell-1)?;
        }
        Ok(())
    };
    for (i,id) in q.rows.clone().enumerate() {
        observe(cancel)?;
        let row = q.order.get(id).ok_or_else(rejected)?;
        visit(2*i, row.endpoints[0])?;
        visit(2*i+1, row.location)?;
        if !q.closed && id+1 == q.rows.end { visit(q.cells-1, row.endpoints[1])?; }
    }
    if let Some(head) = start { emit(head, q.cells-1)?; }
    Ok(())
}

/// 两遍扫描只按真实结果数分配。闭环首尾相连时，最后一串只需改写首串的起始位置。
fn build<'l>(
    q: &Query<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l,u64>>> {
    let (mut count,mut first,mut last) = (0usize,0,0);
    scan(q, cancel, |a,b| {
        if count == 0 { first = a; }
        last = b;
        count = count.checked_add(1).ok_or_else(capacity_error)?;
        Ok(())
    })?;
    if count == 0 { return Ok(None); }
    let join = q.closed && count > 1 && first == 0 && last == q.cells-1;
    let size = (count-usize::from(join)).checked_mul(2).ok_or_else(capacity_error)?;
    observe(cancel)?;
    let mut out = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(size as u64)?)?;
    {
        let mut loan = out.loan();
        scan(q, cancel, |a,b| {
            if join && b == q.cells-1 {
                *loan.as_mut_slice().first_mut().ok_or_else(rejected)? = a as u64;
            } else {
                loan.append(a as u64)?;
                loan.append(b as u64)?;
            }
            Ok(())
        })?;
    }
    let frozen = out.freeze(size).map_err(|(e,_)| e)?;
    Ok(Some(frozen.try_prepare_shared().map_err(|(e,_)| e)?))
}
