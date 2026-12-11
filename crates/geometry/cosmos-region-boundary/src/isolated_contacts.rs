use crate::{
    intersection::{inside, verify_pair},
    storage::{invariant_error, observe},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, FragmentIntersectionPoint};
use cosmos_support_checker::CheckedArrangementRegion;

/// @brief 沿共同排列的出边环派生普通交的孤立点候选。
/// @pre 两份已检材料借用同一面对象，输入总数及逐轮廓归属相同。
/// @post 每个合格位置按原事件精确 (x,y) 字典序访问一次，保留有理或实二次值。
/// @return 绑定不合返回 `ContractMismatch`。回调失败或取消可终止访问；候选须经独立检查后发布。
/// @note 顶点闭包归属取出边环的左扇区。任一入射开边同时属于两闭包时，该点不孤立。
/// 追加极值只细分一条原子开边，若符合孤立判据则与共同排列前件冲突。
/// @complexity 时间 O(C+V+E)，分别为轮廓、顶点、子边数，不含访问回调。额外空间 O(1)。
/// @thread_safety 仅借用不可变材料与排列；回调由当前调用顺序执行。
pub fn visit_isolated_contact_candidates(
    a: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    b: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(FragmentIntersectionPoint<'_, '_, '_, '_, '_>) -> Result<()>,
) -> Result<()> {
    observe(cancel)?;
    let (a, b) = (a.material(), b.material());
    verify_pair(a, b, cancel)?;
    let skeleton = a.faces().components();
    let events = skeleton.rotation().events();
    for vertex in 0..skeleton.vertex_count() {
        observe(cancel)?;
        if is_isolated(a, b, vertex, cancel)? {
            visit(events.point(vertex).ok_or_else(invariant_error)?)?;
        }
    }
    observe(cancel)
}

fn is_isolated(
    a: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    b: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    vertex: usize,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let faces = a.faces();
    let mut touches_a = false;
    let mut touches_b = false;
    for half in faces.components().outgoing(vertex).ok_or_else(invariant_error)? {
        observe(cancel)?;
        let [left, right] = faces.half_edge_faces(half).ok_or_else(invariant_error)?;
        let left_a = inside(a, left)?;
        let left_b = inside(b, left)?;
        if (left_a || inside(a, right)?) && (left_b || inside(b, right)?) {
            return Ok(false);
        }
        touches_a |= left_a;
        touches_b |= left_b;
    }
    Ok(touches_a && touches_b)
}
