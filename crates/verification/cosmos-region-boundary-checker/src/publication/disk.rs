use super::{PreparedRegion, PublishedRegion, encode::Writer, payload::Payload, shape::Shape};
use crate::error::{cancel_at, observe, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::IntegerSign;
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_region_boundary::disk_contacts::MAX_TWICE_RADIUS;
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use core::mem::size_of;

mod identify;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Disk {
    center: [i32; 2],
    twice_radius: u64,
}

impl Disk {
    pub(crate) fn terms(self) -> (i32, i32, u64) {
        (self.center[0], self.center[1], self.twice_radius)
    }
}

const DISK_SHAPE: Shape = Shape { points: 2, edges: 2, walks: 1, components: 2, records: 7 };

/// 仅按固定几何计数筛选。后续仍从同一个实际冻结对象核闭圆盘资格。
pub(crate) fn possible(region: &PublishedRegion) -> bool {
    (region.point_count(), region.edge_count(), region.walk_count(), region.component_count()) == (2, 2, 1, 2)
}

pub(crate) fn identify(region: &PublishedRegion, cancel: CancellationToken<'_>) -> Result<Option<Disk>> {
    identify::disk(&region.payload(), cancel)
}

/// @brief 将发布点集中唯一真实圆心产生的闭盘直接冻结为普通 Region。
/// @pre 两倍半径在 `(0, 2·u32::MAX]`，同次账目已覆盖原借用和本路径控制。
/// @post 从实际冻结记录重建完整双半圆并绑定同一个 PointSet。临时候选只保留定长数值。
/// @complexity 固定 7 条记录及至多 66 位整数幅值，时间和空间均为 O(1)。
pub(crate) fn prepare<'l>(
    source: &PointSet, twice_radius: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    observe(cancel)?;
    require(source.len() == 1 && (1..=MAX_TWICE_RADIUS).contains(&twice_radius))?;
    let initial = source.get(0u32)?;
    let width = write(initial, twice_radius, None, cancel)?;
    let mut owner = BudgetedBuffer::<u32, _>::try_allocate(ledger, BufferLayout::for_capacity(width as u64)?)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(width, 0, cancel)?;
        let words = loan.as_mut_slice();
        require(write(initial, twice_radius, Some(words), cancel)? == width)?;
        before_freeze(words);
    }
    let frozen = owner.freeze(width).map_err(|(error, _)| error)?;
    let expected = source.get(0u32)?;
    let found = identify::disk(&Payload {shape: DISK_SHAPE, words: frozen.as_slice()}, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    require(found == Some(Disk {center: [expected.x(), expected.y()], twice_radius}))?;
    let words = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok(PreparedRegion {words, shape: DISK_SHAPE})
}

fn write(point: Point, diameter: u64, output: Option<&mut [u32]>, cancel: CancellationToken<'_>) -> Result<usize> {
    let [x, y, d] = [i128::from(point.x()), i128::from(point.y()), i128::from(diameter)];
    let mut writer = Writer::new(output, DISK_SHAPE.records, cancel);
    // 两锚点按 (x,y) 规范排序。同载体两弧再按实际起点排序。
    for p in [2*x-d, 2*x+d] {
        writer.begin_record()?;
        writer.word(0)?;
        rational(&mut writer, p, 2)?;
        writer.word(0)?;
        rational(&mut writer, y, 1)?;
    }
    for start in 0..2 {
        writer.begin_record()?;
        for value in [start,1-start,0,1-start,1,0,2] { writer.word(value)?; }
        rational(&mut writer, x, 1)?;
        rational(&mut writer, y, 1)?;
        rational(&mut writer, d*d, 4)?;
    }
    // 唯一材料游走，外部成员是按序的两条边，内部成员是该游走。
    for row in [&[1,2,0,1][..], &[0,2,0,1], &[1,1,0]] {
        writer.begin_record()?;
        for &value in row { writer.word(value)?; }
    }
    let (records, words) = writer.finish()?;
    require(records == DISK_SHAPE.records)?;
    Ok(words)
}

fn rational(writer: &mut Writer<'_, '_>, mut value: i128, mut denominator: u32) -> Result<()> {
    while denominator > 1 && value % 2 == 0 {
        denominator /= 2;
        value /= 2;
    }
    let magnitude = value.unsigned_abs();
    let words = [magnitude as u32, (magnitude >> 32) as u32, (magnitude >> 64) as u32];
    let len = words.iter().rposition(|&word| word != 0).map_or(0, |pos| pos + 1);
    let sign = if value == 0 { IntegerSign::Zero } else if value < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
    writer.raw_rational(sign, &words[..len], &[denominator])
}

pub(crate) fn control_bytes() -> Result<u64> {
    let local = size_of::<([Disk; 6], [Point; 5], [Result<PreparedRegion<'_>>; 3], [Writer<'_, '_>; 3],
        [BufferLayout<u32>; 3], [BudgetedBuffer<'_,u32,Building>; 2], [BudgetedBuffer<'_,u32,Frozen>; 2],
        [PreparedResult<'_,u32>; 3], [Shape; 5], [Payload<'_>; 3], [u64; 18], [u32; 18], [i128; 22],
        [CancellationToken<'_>; 11], [Result<PublishedRegion>; 4], [ResourceLedger; 3])>() as u64;
    resource_entry_control_cost::<u32>()?.checked_add(shared_result_control_cost::<u32>()?)
        .and_then(|sum| sum.checked_add(local)).and_then(|sum| sum.checked_add(identify::control_bytes()))
        .ok_or_else(crate::error::capacity_error)
}

pub(crate) fn identification_control_bytes() -> u64 { identify::control_bytes() }
