use crate::{PublishedRegion, error::{cancel_at, capacity_error, observe, observe_at}, publication::PreparedRegion, source::CheckedRegion};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::MaterialBooleanOperation::{self, Difference, Intersection, Union};
use cosmos_runtime::{BudgetedScratch, LedgerState, ResourceLedger};
use control::control_bytes;
use domain::InputDomain::{self, LineArc, SegmentsOnly};

mod boundary;
mod boundary_support;
mod contact_curves;
mod control;
mod dimension;
mod domain;
mod faces;
pub(crate) mod frontier;
mod geometry;
mod input;
mod integer_contour;
mod isolated;
mod local_intersection;
mod material;
mod multi;
mod network;
mod ordinary;
mod path;
mod polygon_sum;
mod raw;
mod split;
mod winding;
mod wire_clip;

pub use boundary_support::{boundary_support_published_region, boundary_support_published_region_with_outer_control};
pub use contact_curves::contact_curves_published_regions;
pub use dimension::{intersection_dimension_published_regions, intersection_dimension_published_regions_with_outer_control,
    intersection_dimension_published_regions_with_resident_control};
pub use isolated::isolated_contacts_published_regions;
pub use integer_contour::{DirectedFragment, publish_integer_contours};
pub use multi::{
    boolean_many_published_regions, boolean_many_published_regions_with_covered,
    evaluate_published_region_chain, evaluate_published_region_chain_with_covered,
};
pub use network::{PublishedWireNetwork, WireNetworkHalfEdge, build_published_wire_network};
pub use polygon_sum::polygon_minkowski_sum;
pub(crate) use polygon_sum::CheckedConvexSum;
pub use split::split_published_region;
pub use ordinary::ordinary_intersection_published_regions_with_outer_control;
pub use raw::{publish_raw_directed_region, publish_raw_directed_region_with_outer_control};
pub use wire_clip::{clip_published_wire, intersect_published_wire_region_ordinary};
pub(crate) use raw::{geometry_control_bytes, prepare_accounted_strict_contours};
pub(crate) use raw::{filling_control_bytes,prepare_accounted_filled_contours};

pub(crate) const WORKING_SET_LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// @brief 从两个已发布直线段 Region 构建并独立检查二维正则化交集。
/// @pre 两输入在同一坐标合同下，调用只借不可变发布结果。
/// @return 曲边返回 ContractMismatch，取消、预算、表示容量及检查错误按原类别返回。
/// @post 全部原游走和精确有理端点进入共同排列，真面取 AND。仅点或边接触时输出空 Region。
/// 成功结果自持，按本次共同排列派生规范边、游走、分量和稳定编号，可继续精确运算。
/// @complexity N 为输入边数，K 为闭包围盒候选对数，L 为运算中的最大数值位长。
/// 候选扫描使用 O(N+K) 控制槽及 O(L) 位幅值，耗费 O(N log(N+1)) 次精确比较和
/// O(K log(N+1)) 次索引操作。后续沿共同排列的实际顶点、原子边、来源、面和已访问
/// 轴投影候选规模工作；数值、见证和封存槽按各阶段真实规模及位长计量。
/// @thread_safety 使用调用私有账目和独占暂存，无共享可写状态。
pub fn intersect_published_segments(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<PublishedRegion> {
    apply(a, b, Intersection, SegmentsOnly, cancel, 0)
}

/// @brief 构建并独立检查两份已发布直线段 Region 的正则化并集。
/// @post 真面至少属于一份输入时选中。消去两侧皆为内部的边，仅点接触的内部仍属不同分量。
/// 精确输入域、自持结果、错误、工作集和执行成本沿用 [`intersect_published_segments`] 的合同。
pub fn union_published_segments(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<PublishedRegion> {
    apply(a, b, Union, SegmentsOnly, cancel, 0)
}

/// @brief 构建并独立检查两份已发布直线段 Region 的正则化差集 A − B。
/// @post 真面仅属于 A 时选中。输出边界含必要的新生孔，方向保持内部在左。
/// 精确输入域、自持结果、错误、工作集和执行成本沿用 [`intersect_published_segments`] 的合同。
pub fn difference_published_segments(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<PublishedRegion> {
    apply(a, b, Difference, SegmentsOnly, cancel, 0)
}

/// @brief 构建并独立检查两份已发布区域的二维正则化并、交、有序差或对称差。
/// @pre 两份输入沿同一坐标合同，包含有理载体上的非零线段和解析有向非整圆弧。
/// 孔、多个材料分量、空区域及精确有理或二次代数端点可直接输入。
/// @post 按请求运算选取二维材料。仅共享点或曲线的交集为空。
/// 对称差用一次共同排列选取成员位相异的开面，消去结果两侧同为内部的共边，
/// 点接触处沿各连续内部扇区配对边界。
/// 发布结果保留精确载体和端点，可在两输入及本次工作区释放后直接再运算。
/// @return 返回已检自持区域。精确容量不足、预算耗尽、检查拒绝及取消保留各自错误。
/// @complexity 对合格矩形窗口，N 条输入边、M 条结果边和 L 个写入幅值字的求交时间和受控空间 O(N+M+L)。
/// 对合格同轴投影，K 为实际开区间切分数，时间 O((N+K+M) log(N+K+M+1)+L)，
/// 受控空间 O(N+K+M+L)。对合格正交带，H 为原边轴投影与有效开带的实际命中数，
/// 时间 O((N+H+M) log(N+H+M+1))，受控空间 O(N+H+M)。
/// 线弧域并集在总边数至少 128、小侧至多 32 条游走时尝试严格分离。两输入需无孔，
/// 每个内部只有一条游走，且每个分量的受检整数闭盒与另一侧所有闭盒严格分离。
/// N 为输入边点与成员数，G 为大侧游走数，盒检查 O(N+32G)。直接归并用 O(N) 次
/// 精确键比较及号槽，冻结写入另随实际幅值字数线性增长。资格不足转通用路径。
/// 线弧差集对两侧各自无孔且闭壳严格分离的双弧载荷尝试直接发布。右壳接受整圆和
/// 可证明的两盘并壳，左侧另接受两盘交壳。原分数检验严格内含和分离，窗内扫描
/// 有单壳和总访问上限。N 个源记录、K 个窗访问、L 个结果幅值字，O(N log(N+1)+K+L)
/// 次受控比较和字访问，O(N+L) 空间。未决左壳和所有闭盒候选右壳各至多 64 边时，
/// 在同账内处理。每个局部壳均满足三圆开口前件时直接构造四条解析弧；否则作一次
/// 局部通用排列。两个子结果的闭包严格分离，只归并无界外部。
/// 已识别等号、局部域超限及其他资格不足沿原全域差集。
/// 通用路径 N 条输入边、K 对闭包围盒候选的控制空间为 O(N+K)，候选扫描使用
/// O(N log(N+1)) 次精确比较和 O(K log(N+1)) 次索引操作。后续按真实排列及
/// 见证访问规模收费。最坏精度许可 P 内，面构造至多尝试 O(log(P+2)) 次，
/// 每次最多检查 O(log(P+2)) 轮精度，算术按实际位长收费。
/// 大侧至少 128 边且小侧为 1 至 64 边时，正则交可用 O(N) 定宽操作排除严格分离的完整
/// 内部分量。大侧须无孔且每个内部仅一条游走，保留边须至多 64 条且不超过大侧四分之一。
/// 核验逐一确认排除、原持有者和来源后，通用排列只接收两侧的相关闭游走。
/// @thread_safety 仅借用输入，使用调用私有账目和独占暂存。
pub fn boolean_published_regions(
    a: &PublishedRegion,
    b: &PublishedRegion,
    operation: MaterialBooleanOperation,
    cancel: CancellationToken<'_>,
) -> Result<PublishedRegion> {
    apply(a, b, operation, LineArc, cancel, 0)
}

/// 库内适配入口。额外上层控制费计入同一调用工作集，沿用
/// [`boolean_published_regions`] 的几何、检查与错误合同。
pub fn boolean_published_regions_with_outer_control(
    a: &PublishedRegion,
    b: &PublishedRegion,
    operation: MaterialBooleanOperation,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedRegion> {
    apply(a, b, operation, LineArc, cancel, outer_control)
}

fn apply(
    a: &PublishedRegion,
    b: &PublishedRegion,
    operation: MaterialBooleanOperation,
    domain: InputDomain,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedRegion> {
    if matches!((operation, domain), (Union, LineArc)) {
        observe_at(cancel, ErrorStage::InputValidation)?;
    } else {
        observe(cancel)?;
    }
    let exit = path::Request { inputs: [a, b], operation }.fixed_control(domain)?
        .checked_add(outer_control).ok_or_else(capacity_error)?;
    let ledger = pair_ledger(a, b, exit)?;
    run_selected([a, b], operation, domain, &ledger, cancel, true, || {})
}

fn pair_ledger(a: &PublishedRegion, b: &PublishedRegion, exit: u64) -> Result<ResourceLedger> {
    ResourceLedger::new(borrowed_bytes(a, b)?, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

fn borrowed_bytes(a: &PublishedRegion, b: &PublishedRegion) -> Result<u64> {
    let first = a.borrowed_bytes()?;
    if core::ptr::eq(a, b) { return Ok(first); }
    first.checked_add(b.borrowed_bytes()?).ok_or_else(capacity_error)
}

#[cfg(test)]
fn run(
    inputs: [&PublishedRegion; 2],
    operation: MaterialBooleanOperation,
    domain: InputDomain,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    run_selected(inputs, operation, domain, ledger, cancel, false, before_commit)
}

fn run_selected(
    inputs: [&PublishedRegion; 2],
    operation: MaterialBooleanOperation,
    domain: InputDomain,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    allow_specialized: bool,
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let staged = matches!((operation, domain), (Union, LineArc));
    let entry = if staged { observe_at(cancel, ErrorStage::ResourceAdmission) } else { observe(cancel) };
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execute = &Execution { ledger, cancel, domain };
    let requested = path::Request { inputs, operation };
    let result = entry.and_then(|()| requested.prepare(execute, allow_specialized)).and_then(|prepared| {
        before_commit();
        let finished = prepared.finish(cancel);
        if staged { finished.map_err(cancel_at(ErrorStage::Commit)) } else { finished }
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

fn is_clean_entry(ledger: &ResourceLedger) -> bool {
    let snapshot = ledger.snapshot();
    snapshot.state == LedgerState::Open && snapshot.used == snapshot.exit && snapshot.pending == 0
}

struct Execution<'l, 'c> {
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
    domain: InputDomain,
}

impl<'l> Execution<'l, '_> {
    fn slots<T: Default>(&self, count: usize) -> Result<BudgetedScratch<'l, T>> {
        observe(self.cancel)?;
        let mut slots = BudgetedScratch::try_allocate(self.ledger, count)?;
        for _ in 0..count {
            observe(self.cancel)?;
            slots.push(T::default())?;
        }
        Ok(slots)
    }

    fn words(&self, count: usize) -> Result<BudgetedScratch<'l, u32>> {
        BudgetedScratch::try_allocate_filled(self.ledger, count, 0, self.cancel)
    }
}

fn invariant() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}

#[cfg(test)]
#[path = "region_boolean/tests.rs"]
mod tests;
