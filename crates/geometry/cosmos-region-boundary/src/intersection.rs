use crate::{
    RegionIntersectionDimension::{self, Area, Curve, Empty, Point},
    storage::{invariant_error, observe},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{ArrangementMaterial, MaterialMember};
use cosmos_support_checker::CheckedArrangementRegion;

/// @brief 在共同精确排列上判读两个闭区域的普通交最高维。
/// @param a 第一份受检材料成员及其排列和轮廓归属。
/// @param b 第二份受检材料成员。允许选择与 a 相同的输入。
/// @param cancel 在入口、遍历期间和成功返回前观察的取消令牌。
/// @pre 两份凭据必须借自同一真实面对象，且输入总数和逐轮廓归属相同。
/// @return 返回空、点、曲线或面积。绑定不相容返回 `ContractMismatch`。
/// @note 区域是材料真面的并的闭包。共享开边的材料可在相反两侧，共享点的材料
/// 可在不同扇区。扫描沿用已检的精确线弧细分和方向，只读拓扑及成员，不作坐标换算。
/// @complexity C 为轮廓数、F 为真面数、E 为子边数、V 为细分顶点数。
/// 各顶点出边总数为 2E。最坏时间 O(C+F+E+V)，额外空间 O(1)，无分配。
/// @thread_safety 只借不可变输入，结果按值返回。无共享可写状态。
pub fn region_intersection_dimension(
    a: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    b: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionIntersectionDimension> {
    observe(cancel)?;
    let (a, b) = (a.material(), b.material());
    verify_pair(a, b, cancel)?;
    let dimension = scan_intersection(a, b, cancel)?;
    observe(cancel)?;
    Ok(dimension)
}

pub(super) fn verify_pair(
    a: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    b: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let owners_a = a.contour_owners();
    let owners_b = b.contour_owners();
    if !core::ptr::eq(a.faces(), b.faces())
        || a.input_count() != b.input_count()
        || owners_a.len() != owners_b.len()
    {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    for (owner_a, owner_b) in owners_a.iter().zip(owners_b) {
        observe(cancel)?;
        if owner_a != owner_b {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
    }
    Ok(())
}

fn scan_intersection(
    a: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    b: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionIntersectionDimension> {
    let faces = a.faces();
    let skeleton = faces.components();
    for face in 0..faces.face_count() {
        observe(cancel)?;
        if inside(a, face)? && inside(b, face)? {
            return Ok(Area);
        }
    }
    // 编号 2k 和 2k+1 表示同一子边，任取一向即可读取两侧。
    for half in (0..skeleton.half_edge_count()).step_by(2) {
        observe(cancel)?;
        let [left, right] = faces.half_edge_faces(half).ok_or_else(invariant_error)?;
        if (inside(a, left)? || inside(a, right)?) && (inside(b, left)? || inside(b, right)?) {
            return Ok(Curve);
        }
    }
    for vertex in 0..skeleton.vertex_count() {
        observe(cancel)?;
        let mut touches_a = false;
        let mut touches_b = false;
        for half in skeleton.outgoing(vertex).ok_or_else(invariant_error)? {
            observe(cancel)?;
            // 环中每条出边的左侧给出一个局部扇区，逐条遍历覆盖整个顶点星。
            let [left, _] = faces.half_edge_faces(half).ok_or_else(invariant_error)?;
            touches_a |= inside(a, left)?;
            touches_b |= inside(b, left)?;
            if touches_a && touches_b {
                return Ok(Point);
            }
        }
    }
    Ok(Empty)
}

pub(super) fn inside(material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>, face: usize) -> Result<bool> {
    Ok(material.member(face).ok_or_else(invariant_error)? == MaterialMember::Inside)
}
