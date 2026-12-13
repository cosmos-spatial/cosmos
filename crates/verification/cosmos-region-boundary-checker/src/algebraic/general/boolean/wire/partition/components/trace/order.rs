//! 按原始来源走向读取已发布的材料分段。
use super::*;
mod visits;
mod report;
pub use report::{PublishedWireVisitReport, published_wire_visits};
use cosmos_intersection::SourceDirection;
use cosmos_runtime::{resource_entry_control_cost,shared_result_control_cost};
use core::mem::size_of_val;

/// 有向经过与真边共线或共弧时的原号和材料侧。
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct WireVisitBoundary {
    pub piece:usize,
    /// 相对本次实际行进方向。反向重走会交换左右侧。
    pub material_on_left:bool,
}

/// 线集某个来源的一次实际经过。几何和端点均按原方向排列。
pub struct WireSourceVisit<'a> {
    pub source:usize,
    /// 对应原分段表中按规范方向存储的行号。
    pub row:usize,
    pub wire_edge:usize,
    pub subinterval:usize,
    /// 相对规范线边的方向。
    pub direction:SourceDirection,
    pub curve:AlgebraicBoundaryPieceView<'a>,
    /// 开部在材料中的归属。
    pub location:Hit<'a>,
    pub endpoints:[Hit<'a>;2],
    pub boundary:Option<WireVisitBoundary>,
}

pub struct PublishedWireSourceOrder<'a> {
    trace:&'a PublishedWireSourcePartition<'a>,
    words:Option<SharedBuffer<u64>>,
}

impl PublishedWireSourceOrder<'_> {
    pub(crate) fn wire(&self) -> &PublishedSupport { self.trace.wire }
    pub(crate) fn connectivity(&self) -> &Index<'_> { self.trace._index }

    /// 借用原分段表及有向目录。调用方另计自身的取消状态。
    pub(crate) fn borrowed_bytes(&self) -> Result<u64> {
        let directory = self.words.as_ref().map_or(0, |words| words.allocation_bytes());
        borrowed(self.trace, CancellationToken::empty())?
            .checked_add(size_of_val(self) as u64)
            .and_then(|bytes| bytes.checked_add(directory))
            .ok_or_else(capacity_error)
    }

    pub fn len(&self) -> usize { visits::len(self.trace.wire.source_count(), &self.words) }

    pub fn source_range(&self, id: usize) -> Option<Range<usize>> {
        visits::source_range(self.trace.wire.source_count(), &self.words, id)
    }

    /// @brief 二分定位包含该次经过的声明块，借用原分段，不复制标量或来源表。
    /// @post 正向按规范顺序。反向同时交换行序、两端、弧向与共边材料侧。
    /// @complexity J 条声明，时间 O(log(J+1))，常数空间。越界 None。
    pub fn get(&self, i: usize) -> Option<WireSourceVisit<'_>> {
        visits::get(
            self.trace.wire.source_count(), self.trace.wire.edge_count(),
            &self.trace.curves, &self.trace.tables, &self.words, 0, i,
        )
    }
}

impl PublishedWireSourcePartition<'_> {
    /// @brief 从本次已核分段反查每个原始来源的有向经过序列，包含重复行程。
    /// @pre outer 包括 SDK 控制。每条规范边由有向来源子区间无隙覆盖。
    /// @post 每个来源的真片段连续铺满，开闭邻接仍按原线集读取。错误无部分交付。
    /// @complexity J 条声明，时间 O(J log(J+1))，空间 O(J)。不按经过总数分配。
    /// @thread_safety 同步只读，结果借用当前分段表，暂存不跨调用。
    pub fn source_order(
        &self,cancel:CancellationToken<'_>,outer:u64,
    ) -> Result<PublishedWireSourceOrder<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = budget(self,cancel,outer,WORKING_SET_LIMIT)?;
        execute(self,cancel,&ledger,|| {})
    }
}

/// 已发布线集、连通目录、原材料和四份分段载荷保持只读借用。
/// 曲段的拥有者已嵌入分段表，扣除其静态尺寸后只加入实际分配。
pub(super) fn borrowed(trace:&PublishedWireSourcePartition<'_>,cancel:CancellationToken<'_>) -> Result<u64> {
    let curves = trace.curves.borrowed_bytes()?.checked_sub(size_of_val(&trace.curves) as u64)
        .ok_or_else(capacity_error)?;
    let mut total = [
        trace.wire.borrowed_bytes()?,trace._index.source().borrowed_bytes()?,trace._index.index_bytes()?,
        size_of_val(trace) as u64,curves,cancel.borrowed_state_bytes() as u64,
    ].into_iter().try_fold(0u64,|a,n| a.checked_add(n).ok_or_else(capacity_error))?;
    if let Some(tables) = &trace.tables {
        for words in tables { total = total.checked_add(words.allocation_bytes()).ok_or_else(capacity_error)?; }
    }
    Ok(total)
}

pub(super) fn budget(
    trace:&PublishedWireSourcePartition<'_>,cancel:CancellationToken<'_>,outer:u64,limit:u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let local = size_of::<(
        [Result<PublishedWireSourceOrder<'_>>;6],[Result<Option<PreparedResult<'_,u64>>>;5],
        [Result<ResourceLedger>;3],[Directory<'_>;6],[Table<'_>;6],
        [Buffer<'_,traversal::Claim>;3],[traversal::Claim;18],
        [BudgetedScratch<'_,usize>;12],[BudgetedScratch<'_,bool>;6],
        [BudgetedBuffer<'_,u64,cosmos_memory::Frozen>;3],[cosmos_memory::LoanBuffer<'_,u64>;3],
        [SupportSubinterval<'_>;8],[cosmos_support_checker::SupportEdge<'_>;6],
        [Range<usize>;12],[&[u64];12],[&PublishedWireSourcePartition<'_>;14],
        [CancellationToken<'_>;12],[u64;54],[usize;164],[u32;32],
    )>() as u64;
    let fixed = [local,resource_entry_control_cost::<u64>()?,shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(outer,|a,n| a.checked_add(n).ok_or_else(capacity_error))?;
    ResourceLedger::new(borrowed(trace,cancel)?,fixed,limit,limit)
}

pub(super) fn execute<'a>(
    trace:&'a PublishedWireSourcePartition<'a>,cancel:CancellationToken<'_>,ledger:&ResourceLedger,
    before_commit:impl FnOnce(),
) -> Result<PublishedWireSourceOrder<'a>> {
    freeze(trace, cancel, ledger, false, before_commit)
        .map(|words| PublishedWireSourceOrder { trace, words })
}

// 只把无轮廓尾表的旧格式交给借读对象。自持调用在本模块内接手带尾表的缓冲。
fn freeze(
    trace: &PublishedWireSourcePartition<'_>, cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    keep_contours: bool, before_commit: impl FnOnce(),
) -> Result<Option<SharedBuffer<u64>>> {
    let result = prepare(trace, cancel, ledger, keep_contours).and_then(|ready| {
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        let words = if let Some(pending) = ready {
            Some(pending.finish_for_return().map_err(|(e,_)| e)?)
        } else {
            ledger.seal()?;
            None
        };
        Ok(words)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    trace:&PublishedWireSourcePartition<'_>,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
    keep_contours: bool,
) -> Result<Option<PreparedResult<'l,u64>>> {
    observe_at(cancel,ErrorStage::CandidateConstruction)?;
    if trace.is_empty() {
        require(trace.wire.source_count()==0 && trace.wire.edge_count()==0 && trace.wire.contour_count()==0)?;
        return Ok(None);
    }
    let (words,map) = traversal::build(trace,cancel,ledger,keep_contours).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    observe_at(cancel,ErrorStage::CandidateValidation)?;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    // 从实际声明数和来源数独立确定分界，不能让轮廓字被当作额外声明。
    let end = map.as_slice().len().checked_mul(4)
        .and_then(|n| n.checked_add(trace.wire.source_count()))
        .and_then(|n| n.checked_add(1)).ok_or_else(capacity_error)?;
    let (claims, contours) = words.as_slice().split_at_checked(end).ok_or_else(rejected)?;
    verify_order::check(trace, claims, map.as_slice(), cancel, ledger).map_err(validate)?;
    if keep_contours {
        verify_order::contours(trace.wire, contours, cancel).map_err(validate)?;
    } else {
        require(contours.is_empty()).map_err(validate)?;
    }
    Ok(Some(words))
}
