//! 将未检帽候选写入普通 PublishedRegion 的目录格式。

use crate::{PublishedRegion, PublishedRegionGeometry, RegionPoint, RegionRational,
    error::{capacity_error, observe, rejected, require}, publication::{encode::Writer, payload::Payload, shape::Shape}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::Clockwise;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::{IntegerSign, QuadraticBranch::Negative};
use cosmos_region_boundary::{RegionComponentKind::{Exterior, Interior, Hole},
    window_clip::{ClipRational as Q, ClipX, WindowCandidate, WindowEdgeRecord}};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, LedgerSnapshot, PreparedResult, ResourceLedger,
    resource_entry_control_cost, shared_result_control_cost};
use core::mem::size_of;

/// @brief 按发布规范计算精确字数或写入同样的目录。
/// @pre 候选已按稳定编号组织记录，载体来源以此调用的真实输入目录解释。
/// @complexity 时间 O(M+L)，M 为结果边数，L 为写入的数值幅值字数，额外控制 O(1)。
pub(super) fn encode(
    inputs: [&PublishedRegion; 2], candidate: &WindowCandidate<'_>, shape: Shape,
    output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut writer = Writer::new(output, shape.records, cancel);
    for point in candidate.points() {
        writer.begin_record()?;
        for coordinate in point { coordinate_words(&mut writer, coordinate)?; }
    }
    for id in 0..shape.edges {
        let record = candidate.edge(id).ok_or_else(rejected)?;
        let [input, source_edge] = record.carrier_source;
        let geometry = inputs.get(input).and_then(|region| region.edge(source_edge)).ok_or_else(rejected)?.geometry;
        edge(&mut writer, &record, geometry)?;
    }
    for id in 0..shape.walks {
        let walk = candidate.walk(id).ok_or_else(rejected)?;
        writer.begin_record()?;
        writer.word(walk.left_component)?;
        writer.word(walk.members().len())?;
        for &member in walk.members() { writer.word(member)?; }
    }
    for id in 0..shape.components {
        let component = candidate.component(id).ok_or_else(rejected)?;
        writer.begin_record()?;
        writer.word(match component.kind { Exterior => 0, Interior => 1, Hole => 2 })?;
        writer.word(component.members.len())?;
        for member in component.members {
            observe(cancel)?;
            writer.word(member)?;
        }
    }
    let (records, words) = writer.finish()?;
    require(records == shape.records)?;
    Ok(words)
}

fn edge(writer: &mut Writer<'_, '_>, record: &WindowEdgeRecord, geometry: PublishedRegionGeometry<'_>) -> Result<()> {
    writer.begin_record()?;
    let [a, b] = record.endpoints;
    for value in [a, b, record.walk, record.successor, record.left_component, record.right_component] { writer.word(value)?; }
    let (tag, coefficients) = match geometry {
        PublishedRegionGeometry::Segment { a, b, c } => (0, [a, b, c]),
        PublishedRegionGeometry::Arc { h, k, radius_squared, direction } => {
            (if matches!(direction, Clockwise) { 1 } else { 2 }, [h, k, radius_squared])
        }
    };
    writer.word(tag)?;
    for value in coefficients {
        writer.raw_rational(value.sign(), value.numerator_limbs(), value.denominator_limbs())?;
    }
    Ok(())
}

pub(in crate::publication) fn coordinate_words(writer: &mut Writer<'_, '_>, value: ClipX) -> Result<()> {
    writer.word(match value.radical {
        None => 0,
        Some((Negative, _)) => 1,
        Some(_) => 2,
    })?;
    rational(writer, value.center)?;
    if let Some((_, squared)) = value.radical { rational(writer, squared)?; }
    Ok(())
}

pub(in crate::publication) fn rational(writer: &mut Writer<'_, '_>, value: Q) -> Result<()> {
    let [n, d] = value.parts();
    let sign = match n.cmp(&0) {
        core::cmp::Ordering::Less => IntegerSign::Negative,
        core::cmp::Ordering::Equal => IntegerSign::Zero,
        core::cmp::Ordering::Greater => IntegerSign::Positive,
    };
    let words = |value: u64| [value as u32, (value >> 32) as u32];
    let length = |words: [u32; 2]| if words[1] != 0 { 2 } else { usize::from(words[0] != 0) };
    let (n, d) = (words(n.unsigned_abs()), words(d as u64));
    writer.raw_rational(sign, &n[..length(n)], &d[..length(d)])
}

/// 保守叠加资格、建造、目录编解码、独立扫描及移交的具名控制槽。两份动态映射分别由 Runtime 计费。
pub(crate) fn control_bytes() -> Result<u64> {
    use super::adapter::View;
    use super::source::{Bounds, Edge, Source};
    use crate::publication::PreparedRegion;
    use crate::{PublishedRegionEdge, PublishedRegionWalk};
    use cosmos_region_boundary::window_clip::{WindowCapSlot, WindowCarrier, WindowComponentRecord, WindowCounts,
        WindowInputCounts, WindowInputEdge, WindowPlan, WindowWalkRecord};
    let stage = size_of::<(
        [[&crate::PublishedRegion; 2]; 4], [Result<ResourceLedger>; 2], [LedgerSnapshot; 3],
        [Result<Option<PreparedRegion<'_>>>; 3], [Result<crate::PublishedRegion>; 2],
        [Result<Option<WindowPlan<'_, View<'_>>>>; 3], [Result<View<'_>>; 4], [Option<Source<'_>>; 4],
        [Option<Bounds>; 8], [Option<Edge<'_>>; 8], [WindowInputEdge; 6], [WindowCarrier; 6],
        [WindowInputCounts; 3], [WindowCounts; 3], [WindowEdgeRecord; 3], [WindowWalkRecord; 3], [WindowComponentRecord; 3],
        [Result<Option<Edge<'_>>>; 8], [PublishedRegionEdge<'_>; 12], [PublishedRegionWalk<'_>; 4],
        [Option<WindowCapSlot>; 6], [WindowCandidate<'_>; 3], [BudgetedScratch<'_, usize>; 6],
        [BudgetedScratch<'_, WindowCapSlot>; 3], [BudgetedScratch<'_, u8>; 2],
        [BufferLayout<u32>; 3], [BudgetedBuffer<'_, u32, Building>; 2], [BudgetedBuffer<'_, u32, Frozen>; 2],
        [PreparedResult<'_, u32>; 3],
        [Writer<'_, '_>; 4], [Shape; 7], [Payload<'_>; 3], [RegionPoint<'_>; 14], [RegionRational<'_>; 14],
        [Q; 48], [ClipX; 18], [i128; 36], [usize; 64], [CancellationToken<'_>; 8],
    )>() + super::check::control_bytes();
    let runtime = resource_entry_control_cost::<u32>()?;
    let publication = shared_result_control_cost::<u32>()?;
    runtime.checked_add(publication).and_then(|total| total.checked_add(stage as u64)).ok_or_else(capacity_error)
}
