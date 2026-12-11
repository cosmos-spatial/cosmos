use crate::{
    PublishedSupport, check::{self, Numbers, Scratch}, encode,
    error::{observe, overflow, rejected, require},
    payload::{Payload, Shape}, pair_scan::{PairStorage, index_count},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{CanonicalSupport, ContourInput, FragmentCandidates, QualifiedContours, SupportPredicates, fragment_pair_recheck_layouts};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};
use cosmos_runtime::{BudgetedBuffer, LedgerState, PreparedResult, ResourceLedger};
use core::{cmp::Ordering, mem::size_of};

mod disjoint_curves;
pub(crate) use disjoint_curves::{disjoint_curve_control_bytes, prepare_disjoint_common_curves};
pub(crate) use disjoint_curves::prepare_selected as prepare_disjoint_selected_curves;

/// 规划本入口动态申请峰值。借用轮廓、事件、闭盒批及执行控制成本须由调用方另计。
/// 读取准确幅值及记录数量，O(V+E+P+J) 控制遍历，无申请或账目变更。
pub fn support_publication_allocation_bytes(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    batch: &FragmentCandidates<'_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    Plan::new(support, batch, cancel)?.peak()
}

/// @brief 从同一权威原轮廓的完整闭盒候选与规范支撑候选发布自持只读结果。
/// @pre 两个借用批绑定同一原轮廓切片。账目专供本次调用，状态 Open 且除静态 E
/// 无其他动态责任。调用方按执行合同将所有入参借用和执行控制登记至 B/E，
/// 动态布局可由 `support_publication_allocation_bytes` 规划。
/// @post 成功实际冻结载荷同时满足完整几何、规范拓扑、排序及有向来源；
/// 所有临时区先退账，原载荷和完整共享控制块只移交一次，结果独立于输入和账目。
/// @complexity N 原始出现、K 闭盒对、V 点、E 边、P 子区间、J 来源、W 幅值字、
/// L 分量位许可。时间 O(W+(N log(N+1)+P+V+E log(E+1)+J log(J+1)+K log(N+V+E+2))L³)，
/// 动态空间为 O(W+V+E+N+J) 字及 O(L) 幅值工作位。
/// @note 异载体共点从原轮廓独立枚举。生产的闭盒配对表仅保留既有 API 的来源绑定。
/// @thread_safety 本次资源账目和暂存独占；最后观察取消后进入无其他业务步骤的发布。
pub fn publish_canonical_support(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    batch: &FragmentCandidates<'_, '_, '_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    publish(support, batch, ledger, cancel, |_| Ok(()))
}

fn publish(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    batch: &FragmentCandidates<'_, '_, '_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]) -> Result<()>,
) -> Result<PublishedSupport> {
    if !is_clean_entry(ledger) {
        observe(cancel)?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let result = prepare(support, batch, ledger, cancel, before_freeze)
        .and_then(|prepared| prepared.finish(cancel));
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

pub(crate) fn is_clean_entry(ledger: &ResourceLedger) -> bool {
    let snapshot = ledger.snapshot();
    snapshot.state == LedgerState::Open && snapshot.used == snapshot.exit && snapshot.pending == 0
}

/// 已核对冻结载荷及共享控制块仍归同次账目。仅可在全部暂存归还后消费并移交。
/// 丢弃此值先释放载荷及共享块再退账，由账目的所有者负责封账。
#[must_use]
pub struct PreparedSupport<'l> {
    words: PreparedResult<'l, u32>,
    shape: Shape,
}

impl<'l> PreparedSupport<'l> {
    /// 联合提交继续移交实际核对过的载荷，并保留其同批目录。
    pub(crate) fn into_parts(self) -> (PreparedResult<'l, u32>, Shape) {
        (self.words, self.shape)
    }

    /// 全部临时责任已归还后，由最后一次取消观察进入同一载荷的移交。
    /// 账目若仍有暂存责任则拒绝移交。失败已释放本载荷，调用方随后封账。
    pub fn finish(self, cancel: CancellationToken<'_>) -> Result<PublishedSupport> {
        observe(cancel)?;
        let words = self.words.finish_for_return().map_err(|(error, _owner)| error)?;
        Ok(PublishedSupport::new(words, self.shape))
    }
}

/// 冻结并独立核对同批支撑。在调用的 Open 账目中覆盖仍存活的几何暂存和本步申请峰值。
/// 时间与空间沿用 [`publish_canonical_support`]，仅返回绑定账目的待发布载荷。
pub(crate) fn prepare<'l>(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    batch: &FragmentCandidates<'_, '_, '_, '_, '_>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]) -> Result<()>,
) -> Result<PreparedSupport<'l>> {
    let (h, e) = batch.component_limits();
    prepare_from_original(support, batch.original_contours(), [h, e], ledger, cancel, before_freeze)
}

/// 仅接受仍借同一原轮廓的规范支撑候选。位长许可随本次来源构造进入。
pub(crate) fn prepare_from_original<'l>(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    original: &[ContourInput<'_, '_, '_>],
    bits: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]) -> Result<()>,
) -> Result<PreparedSupport<'l>> {
    let plan = Plan::from_original(support, original, bits, cancel)?;
    let snapshot = ledger.snapshot();
    let peak = plan.peak()?;
    let needed = snapshot.borrowed.checked_add(snapshot.used)
        .and_then(|charged| charged.checked_add(snapshot.pending))
        .and_then(|fixed| fixed.checked_add(peak)).ok_or_else(overflow)?;
    if needed > snapshot.reserved {
        return Err(Error::new(ErrorCode::BudgetExceeded));
    }
    let mut owner = BudgetedBuffer::try_allocate(ledger, plan.payload)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(plan.payload.capacity(), 0, cancel)?;
        let words = loan.as_mut_slice();
        require(encode::encode(support, plan.shape, Some(words), cancel)? == plan.payload.capacity())?;
        before_freeze(words)?;
    }
    let frozen = owner.freeze(plan.payload.capacity()).map_err(|(error, _owner)| error)?;
    let data = Payload { shape: plan.shape, words: frozen.as_slice() };
    verify_with_qualification(data, support.events().original_contours(), support.events().qualified_contours(), bits, &plan, ledger, cancel)?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(PreparedSupport { words, shape: plan.shape })
}

#[cfg(test)]
fn verify(
    data: Payload<'_>, original: &[ContourInput<'_, '_, '_>], bits: [u64; 2],
    plan: &Plan, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    verify_with_qualification(data, original, None, bits, plan, ledger, cancel)
}

fn verify_with_qualification<'b, 'a, 'n, 'd>(
    data: Payload<'_>,
    original: &'b [ContourInput<'a, 'n, 'd>],
    qualification: Option<QualifiedContours<'b, 'a, 'n, 'd>>,
    bits: [u64; 2],
    plan: &Plan,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut indices = BudgetedBuffer::try_allocate(ledger, plan.indices)?;
    let mut amplitudes = BudgetedBuffer::try_allocate(ledger, plan.amplitudes)?;
    let mut indices = indices.loan();
    let mut amplitudes = amplitudes.loan();
    indices.fill_to(plan.indices.capacity(), 0, cancel)?;
    amplitudes.fill_to(plan.amplitudes.capacity(), 0, cancel)?;
    let (source_map, rest) = indices.as_mut_slice().split_at_mut(plan.shape.sources);
    let (claims, rest) = rest.split_at_mut(plan.shape.claims);
    let (edges, rest) = rest.split_at_mut(plan.shape.edges);
    let (incidences, rest) = rest.split_at_mut(plan.shape.edges * 2);
    let (anchors, broad) = rest.split_at_mut(plan.shape.points);
    let (pair_work, rest) = amplitudes.as_mut_slice().split_at_mut(plan.pair_work);
    let (pair_output, rest) = rest.split_at_mut(plan.pair_output);
    let (compare, workspace) = rest.split_at_mut(plan.compare.amplitude_layout().capacity());
    let predicates = SupportPredicates::new(compare, &plan.compare, cancel)?;
    let mut numbers = Numbers {
        predicates, workspace, capacity: &plan.capacity, scratch: &plan.scratch, cancel,
    };
    let pairs = PairStorage { indices: broad, work: pair_work, output: pair_output };
    check::verify(
        data, original, qualification, bits,
        Scratch { source_map, claims, edges, incidences, anchors, pairs }, &mut numbers,
    )
}

struct Plan {
    shape: Shape,
    payload: BufferLayout<u32>,
    indices: BufferLayout<u64>,
    amplitudes: BufferLayout<u32>,
    pair_work: usize,
    pair_output: usize,
    compare: QuadraticComparisonCapacity,
    capacity: NaturalCapacity,
    scratch: NaturalCapacity,
}

impl Plan {
    fn new(
        support: &CanonicalSupport<'_, '_, '_, '_>,
        batch: &FragmentCandidates<'_, '_, '_, '_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let (h, e) = batch.component_limits();
        Self::from_original(support, batch.original_contours(), [h, e], cancel)
    }

    fn from_original(
        support: &CanonicalSupport<'_, '_, '_, '_>, original: &[ContourInput<'_, '_, '_>],
        bits: [u64; 2], cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        if !core::ptr::eq(support.events().original_contours(), original) {
            return Err(rejected());
        }
        let shape = encode::shape(support, cancel)?;
        let words = encode::encode(support, shape, None, cancel)?;
        Self::from_payload(shape, words, support.component_limit(), bits)
    }

    fn from_payload(
        shape: Shape,
        words: usize,
        component_limit: u64,
        [h, e]: [u64; 2],
    ) -> Result<Self> {
        let broad = index_count(shape.sources)?;
        let indices = shape.edges.checked_mul(3)
            .and_then(|size| size.checked_add(shape.points))
            .and_then(|size| size.checked_add(shape.sources))
            .and_then(|size| size.checked_add(shape.claims))
            .and_then(|size| size.checked_add(broad)).ok_or_else(overflow)?;
        let (pair_work, pair_output, pair_bits) = fragment_pair_recheck_layouts(h, e)?;
        let bits = component_limit.max(pair_bits);
        let compare = quadratic_comparison_capacity(bits)?;
        let capacity = NaturalCapacity::for_max_bits(bits)?;
        let scratch = NaturalCapacity::for_max_bits(bits.checked_add(1).ok_or_else(overflow)?)?;
        let amplitudes = scratch.limb_capacity().checked_mul(4)
            .and_then(|size| size.checked_add(compare.amplitude_layout().capacity()))
            .and_then(|size| size.checked_add(pair_work))
            .and_then(|size| size.checked_add(pair_output)).ok_or_else(overflow)?;
        Ok(Self {
            shape, payload: layout(words)?, indices: layout(indices)?, amplitudes: layout(amplitudes)?,
            pair_work, pair_output, compare, capacity, scratch,
        })
    }

    fn peak(&self) -> Result<u64> {
        let check = self.indices.allocation_bytes().checked_add(self.amplitudes.allocation_bytes()).ok_or_else(overflow)?;
        let control = SharedControlLayout::<u32>::for_type()?.allocation_bytes();
        self.payload.allocation_bytes().checked_add(check.max(control)).ok_or_else(overflow)
    }
}

fn layout<T: cosmos_memory::BufferElement>(words: usize) -> Result<BufferLayout<T>> {
    BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)
}

/// 冻结发布的局部控制。Runtime 封装、精确谓词及批量缓冲请求由调用方另计。
pub(crate) fn publication_control_bytes() -> usize {
    use crate::{SupportCarrier, SupportPoint, SupportRational, SupportSubinterval, SupportEdge};
    use cosmos_intersection::{CanonicalEdgeView, CanonicalSubinterval, CanonicalSubintervals, FragmentIntersectionPoint};

    let prepare = size_of::<(
        Plan, Result<Plan>, [Shape; 3], Payload<'_>, [Result<u64>; 3],
        [&ResourceLedger; 3], [CancellationToken<'_>; 4],
        [Result<SupportPredicates<'_, '_>>; 2], Scratch<'_>, Numbers<'_, '_>,
        [&mut [u64]; 9], [&mut [u32]; 7], PairStorage<'_>,
    )>();
    // 编码和独立核验串行。布局目录与幅值写入共享同一个 Writer。
    let encode = size_of::<(
        Option<&mut [u32]>, [CanonicalSubintervals<'_, '_, '_, '_>; 2],
        Option<CanonicalEdgeView<'_, '_, '_>>, Option<CanonicalSubinterval<'_, '_, '_, '_>>,
        [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 3], [SupportPoint<'_>; 2],
        [SupportRational<'_>; 4], SupportCarrier<'_>, [&[u32]; 4], [usize; 24],
        [Result<usize>; 3], [Result<()>; 3],
    )>();
    // 核验依次核来源、拓扑及异载体交点。这里覆盖活跃记录读视图、排序和二分的控制。
    let check = size_of::<(
        [Payload<'_>; 5], [SupportEdge<'_>; 5], [SupportSubinterval<'_>; 3],
        [SupportCarrier<'_>; 4], [SupportPoint<'_>; 12], [SupportRational<'_>; 8],
        [&[u64]; 8], [&[u32]; 5], [Result<Ordering>; 4], [usize; 32], [Result<()>; 4],
    )>();
    // Runtime 的共享入口报价覆盖两个构建缓冲的操作和一份 loan。
    // 核验阶段另有冻结载荷与第二份活跃 loan。
    let retained = size_of::<(BudgetedBuffer<'_, u32, cosmos_memory::Frozen>, cosmos_memory::LoanBuffer<'_, u32>)>();
    prepare + encode.max(check + retained)
}

#[cfg(test)]
#[path = "publish_test.rs"]
mod tests;
