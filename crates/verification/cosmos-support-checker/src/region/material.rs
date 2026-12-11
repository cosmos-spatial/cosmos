use super::RegionOwnership;
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{ArrangementMaterial, MaterialMember, SourceDirection};

pub(super) fn verify_binding(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    authority: RegionOwnership<'_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let events = candidate.faces().components().rotation().events();
    let valid = authority.contour_owners.len() == events.original_contours().len()
        && candidate.contour_owners().len() == authority.contour_owners.len()
        && candidate.input_count() == authority.input_count
        && candidate.input() == Some(authority.input)
        && authority.input < authority.input_count;
    if !valid {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    for (&expected, &actual) in authority
        .contour_owners
        .iter()
        .zip(candidate.contour_owners())
    {
        observe(cancel)?;
        if expected >= authority.input_count || expected != actual {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
    }
    Ok(())
}

/// @brief 对真实面候选逐边核对材料差与原始出现的实际方向。
/// @pre 面的连通类、唯一外部、原子边来源及选中输入的权威归属已分别核对。
/// @post 同一输入不能重走实际开边，且位标签满足外部锚定、全覆盖及每条边的唯一差值。
/// @complexity A 原子边、J 原出现总数、E 子边、F 面，O(A+J+E+F) 时间，O(1) 槽。
pub(super) fn verify(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let faces = candidate.faces();
    let skeleton = faces.components();
    let events = skeleton.rotation().events();
    let input = candidate.input().ok_or_else(rejected)?;
    require(candidate.member(faces.unbounded_face()) == Some(MaterialMember::Outside))?;
    for face in 0..faces.face_count() {
        observe(cancel)?;
        require(candidate.member(face).is_some())?;
    }
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        let mut delta = 0;
        for (source, direction) in events.edge_sources(atom).ok_or_else(rejected)? {
            observe(cancel)?;
            let original = events.source(source).ok_or_else(rejected)?;
            if candidate.contour_owners()[original.contour()] == input {
                require(delta == 0)?;
                delta = match direction {
                    SourceDirection::Forward => 1,
                    SourceDirection::Reverse => -1,
                };
            }
        }
        require(candidate.atom_delta(atom) == Some(delta))?;
        for edge in skeleton.subedges(atom).ok_or_else(rejected)? {
            observe(cancel)?;
            for (half, signed) in [(2 * edge, delta), (2 * edge + 1, -delta)] {
                let [left, right] = faces.half_edge_faces(half).ok_or_else(rejected)?;
                let l = candidate.member(left).ok_or_else(rejected)?;
                let r = candidate.member(right).ok_or_else(rejected)?;
                require(
                    i8::from(l == MaterialMember::Inside) - i8::from(r == MaterialMember::Inside)
                        == signed,
                )?;
                require(
                    candidate.half_edge_delta(half) == Some(signed)
                        && candidate.half_edge_members(half) == Some([l, r]),
                )?;
            }
        }
    }
    Ok(())
}
