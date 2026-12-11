use super::{contact_curves::read_curve, payload::Directory, verify as frozen};
use crate::{error::{observe, rejected, require}, source::{CheckedRegion, Material}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, MaterialMember::Inside, PrimitiveFragment};
use cosmos_region_boundary::RegionBoundaryGeometry;

/// @brief 从独立核对过的真面成员逐子边验证冻结的接触曲段。
/// @pre 材料来自同一次实际发布输入适配，候选目录和片段记录已经冻结。
/// @post 每个两侧均无公共内部且被两输入闭包覆盖的开原子边恰对应一条冻结曲段。
/// 检查真实事件端点、载体和弧向，不采用候选的差值选择、源范围或计算极值。
/// @complexity A 原子边、E 子边、L 载荷字数，O(A+E+L) 时间，O(1) 固定控制空间。
/// @thread_safety 只读材料与冻结字槽，无共享可写状态。
pub(super) fn verify(
    [a, b]: [&CheckedRegion<'_>; 2],
    data: &Directory<'_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let (a, b) = (a.material(), b.material());
    require(core::ptr::eq(a.faces(), b.faces())
        && core::ptr::eq(a.contour_owners(), b.contour_owners())
        && a.input_count() == 2 && b.input_count() == 2
        && a.input() == Some(0) && b.input() == Some(1))?;
    data.verify()?;
    let skeleton = a.faces().components();
    let events = skeleton.rotation().events();
    let mut output = 0;
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        if !is_contact_atom([a, b], atom, cancel)? {
            continue;
        }
        let curve = read_curve(data, output)?;
        let edge = events.edge(atom).ok_or_else(rejected)?;
        let [start, end] = edge.endpoints();
        require(start != end)?;
        let source = events.source_fragment(edge.carrier_source()).ok_or_else(rejected)?;
        let expected = match source {
            PrimitiveFragment::Segment { line, .. } => {
                require(start < end)?;
                RegionBoundaryGeometry::Segment(line)
            }
            PrimitiveFragment::Arc { circle, .. } =>
                RegionBoundaryGeometry::Arc { circle, direction: ArcDirection::Counterclockwise },
        };
        frozen::geometry(curve.geometry, expected, cancel)?;
        for (actual, vertex) in curve.endpoints.into_iter().zip([start, end]) {
            frozen::point(actual, events.point(vertex).ok_or_else(rejected)?, cancel)?;
        }
        // 解码成功已证明 output < data.count。
        output += 1;
    }
    require(output == data.count)?;
    observe(cancel)
}

fn is_contact_atom(
    [a, b]: [&Material<'_>; 2],
    atom: usize,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let skeleton = a.faces().components();
    let mut selected = None;
    for subedge in skeleton.subedges(atom).ok_or_else(rejected)? {
        observe(cancel)?;
        let half = subedge.checked_mul(2).ok_or_else(rejected)?;
        let [al, ar] = a.half_edge_members(half).ok_or_else(rejected)?.map(|m| m == Inside);
        let [bl, br] = b.half_edge_members(half).ok_or_else(rejected)?.map(|m| m == Inside);
        // 两闭包包含本开边。任一侧属于公共内部时，本开边已被它的闭包覆盖。
        let contact = (al || ar) && (bl || br) && !(al && bl) && !(ar && br);
        if let Some(previous) = selected {
            require(previous == contact)?;
        }
        selected = Some(contact);
    }
    selected.ok_or_else(rejected)
}
