use super::super::{payload::Payload, verify::point};
use crate::{error::{observe, rejected, require}, source::CheckedRegion};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::MaterialMember::Inside;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

const COVERS_A: u8 = 1;
const COVERS_B: u8 = 2;
const COMMON_EDGE: u8 = 4;

/// @brief 从两份已检材料及细分子边端点独立认证实际冻结点目录。
/// @pre 两份材料对应同一完整排列；目录与坐标字均已冻结。
/// @post 逐个核对全顶点上的预期成员与顺序，证明没有遗漏、多余或改变的坐标。
/// @complexity E 为无向子边数，V 为细分顶点数，L 为已检点载荷字数。
/// 时间 O(E+V+L)，动态空间恰为 V 个顶点标记及其受控分配开销。
pub(super) fn verify(
    [a, b]: [&CheckedRegion<'_>; 2],
    data: &Payload<'_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let (a, b) = (a.material(), b.material());
    require(core::ptr::eq(a.faces(), b.faces()) && a.input() == Some(0) && b.input() == Some(1))?;
    data.verify_directory()?;
    let skeleton = a.faces().components();
    let events = skeleton.rotation().events();
    let mut marks = BudgetedScratch::try_allocate(ledger, skeleton.vertex_count())?;
    for _ in 0..skeleton.vertex_count() {
        observe(cancel)?;
        marks.push(0u8)?;
    }
    for half in (0..skeleton.half_edge_count()).step_by(2) {
        observe(cancel)?;
        let edge = skeleton.half_edge(half).ok_or_else(rejected)?;
        let covers_a = a.half_edge_members(half).ok_or_else(rejected)?.contains(&Inside);
        let covers_b = b.half_edge_members(half).ok_or_else(rejected)?.contains(&Inside);
        // 共同开边的证据须在本条子边内合取，端点只累计各边已成立的标志。
        let flags = u8::from(covers_a) * COVERS_A
            | u8::from(covers_b) * COVERS_B
            | u8::from(covers_a && covers_b) * COMMON_EDGE;
        for vertex in edge.endpoints {
            *marks.as_mut_slice().get_mut(vertex).ok_or_else(rejected)? |= flags;
        }
    }
    let mut output = 0;
    for (vertex, &flags) in marks.as_slice().iter().enumerate() {
        observe(cancel)?;
        if flags == (COVERS_A | COVERS_B) {
            // 真实事件保持独立核验过的严格字典序。若辅助后缀满足判据，拒绝候选。
            let expected = events.point(vertex).ok_or_else(rejected)?;
            point(data.point(output)?, expected, cancel)?;
            output += 1;
        }
    }
    require(output == data.shape.points)
}
