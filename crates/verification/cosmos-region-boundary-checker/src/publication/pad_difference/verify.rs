use super::{
    directory::Directory, plan::Plan, slots::add,
    super::{PublishedRegionEdge, payload::Payload, separate::compare::Keys},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use core::cmp::Ordering;

/// @brief 根据实际来源与已证集合关系核对冻结候选的完整几何和拓扑。
/// @post 逐一检查所有应保留的壳和孔。反编号只定位待核记录，实际顺序、旋向、
/// 后继、组件成员、孔所属及外部归属均从冻结结果与原输入直接核验。
/// @complexity O(N+L) 次记录和字读取、O(N) 次精确键比较。N 为边点与成员，L 为幅值字数。
pub(super) fn check(
    output: &Payload<'_>, sources: &[Payload<'_>; 2], plan: &Plan<'_, '_>, maps: &Directory<'_>,
    keys: &mut Keys<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    output.verify_directory()?;
    check_origins(output, sources, plan, maps, cancel)?;
    check_order(output, keys, cancel)?;
    check_components(output, plan, cancel)
}

fn check_origins(
    output: &Payload<'_>, sources: &[Payload<'_>; 2], plan: &Plan<'_, '_>, maps: &Directory<'_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for (side, source) in sources.iter().enumerate() {
        for (id, shell) in plan.layers[side].shells.as_slice().iter().enumerate() {
            observe(cancel)?;
            let Some(owner) = plan.material(side, id)? else { continue; };
            let number = maps.walks.stable(side, id)?;
            let walk = output.walk(number)?;
            let parent = output.walk(maps.walks.stable(0, owner)?)?;
            require(walk.left_component == parent.left_component && walk.edge_count() == 2)?;
            let [e, f] = shell.edges;
            let [a, b] = [maps.edges.stable(side, e)?, maps.edges.stable(side, f)?];
            require(walk.edge(0) == Some(a.min(b)) && walk.edge(1) == Some(a.max(b)))?;
            let right = output.edge(a)?.right_component;
            let kind = if side == 0 { Exterior } else { Hole };
            require(output.component(right)?.kind == kind)?;
            for (original, actual, next) in [(e, a, b), (f, b, a)] {
                let edge = source.edge(original)?;
                let received = output.edge(actual)?;
                require(received.walk == number && received.successor == next
                    && received.left_component == walk.left_component && received.right_component == right)?;
                for (i, p) in edge.endpoints.into_iter().enumerate() {
                    let actual_point = received.endpoints[i ^ side];
                    require(actual_point == maps.points.stable(side, p)?)?;
                    same(output.raw_record(actual_point)?, source.raw_record(p)?, cancel)?;
                }
                let candidate = output.raw_record(output.shape.points + actual)?;
                let original = source.raw_record(source.shape.points + original)?;
                require(candidate.get(6) == Some(if side == 0 { &2 } else { &1 }))?;
                same(candidate.get(7..).ok_or_else(rejected)?, original.get(7..).ok_or_else(rejected)?, cancel)?;
            }
        }
    }
    Ok(())
}

pub(super) fn same(a: &[u32], b: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    require(a.len() == b.len())?;
    for (a, b) in a.chunks(256).zip(b.chunks(256)) {
        observe(cancel)?;
        require(a == b)?;
    }
    Ok(())
}

pub(super) fn check_order(output: &Payload<'_>, keys: &mut Keys<'_, '_>, cancel: CancellationToken<'_>) -> Result<()> {
    let mut point = None;
    for i in 0..output.shape.points {
        observe(cancel)?;
        let current = output.point(i)?;
        if let Some(previous) = point { require(keys.points(previous, current)? == Ordering::Less)?; }
        point = Some(current);
    }
    let mut edge = None::<PublishedRegionEdge<'_>>;
    for i in 0..output.shape.edges {
        observe(cancel)?;
        let current = output.edge(i)?;
        if let Some(previous) = edge {
            require(keys.edges([&previous, &current], [previous.endpoints, current.endpoints])? == Ordering::Less)?;
        }
        edge = Some(current);
    }
    let mut start = None;
    for i in 0..output.shape.walks {
        observe(cancel)?;
        let current = output.walk(i)?.edge(0).ok_or_else(rejected)?;
        require(start.is_none_or(|prev| prev < current))?;
        start = Some(current);
    }
    Ok(())
}

fn check_components(output: &Payload<'_>, plan: &Plan<'_, '_>, cancel: CancellationToken<'_>) -> Result<()> {
    let mut first = [None; 2];
    let mut walks = 0;
    let mut edges = 0;
    for id in 0..output.shape.components {
        observe(cancel)?;
        let component = output.component(id)?;
        let expected = if id == 0 { Exterior } else if id <= plan.materials { Interior } else { Hole };
        require(component.kind == expected)?;
        if id != 0 {
            let head = component.member(0).ok_or_else(rejected)?;
            let slot = usize::from(expected == Hole);
            require(first[slot].is_none_or(|prev| prev < head))?;
            first[slot] = Some(head);
        }
        match expected {
            Exterior => require(component.member_count() == plan.materials * 2)?,
            Hole => require(component.member_count() == 2)?,
            Interior => {}
        }
        let mut previous = None;
        let mut shells = 0;
        for member in component.members() {
            observe(cancel)?;
            require(previous.is_none_or(|p| p < member))?;
            previous = Some(member);
            if expected == Interior {
                let walk = output.walk(member)?;
                require(walk.left_component == id)?;
                shells += usize::from(output.edge(walk.edge(0).ok_or_else(rejected)?)?.right_component == 0);
                walks = add(walks, 1)?;
            } else {
                require(output.edge(member)?.right_component == id)?;
                edges = add(edges, 1)?;
            }
        }
        if expected == Interior { require(shells == 1)?; }
    }
    require(walks == output.shape.walks && edges == output.shape.edges)?;
    Ok(())
}
