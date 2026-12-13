//! 用最低顶点和独立竖向射线核定实际开面的绝对覆盖数。
use super::{components::{group_atoms,in_box},ray,rotation::Rotation};
use crate::algebraic::general::{
    buffer::{Buffer,filled},events::{Arrangement,visit_closed_bounds},
    generate::Fragments,geometry::{Geometry,Point},
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

#[derive(Clone,Copy)]
struct Set { parent:usize, size:usize }

fn root(sets:&mut [Set],mut at:usize) -> usize {
    while at!=sets[at].parent {
        sets[at].parent=sets[sets[at].parent].parent;
        at=sets[at].parent;
    }
    at
}

/// @brief 在每个真实连通骨架上独立给出绝对材料覆盖锚。
/// @pre 实际闭原子边覆盖无未切分交汇，左周期和环序来自独立核验。
/// @post 最低顶点下方为该骨架自身外面。在别的骨架中该点与开扇区同属一面，
/// 用正 y 射线核定其它闭有向链的总绕数，直接核对候选该周期分值。
/// @complexity O(V+E) 控制和近线性并查，再按重合分量盒与实际射线候选收费。
pub(super) fn verify<const N:usize>(
    g:&mut Geometry<'_, '_>,fragments:&Fragments<'_>,arrangement:&Arrangement<'_>,
    rotation:&Rotation<'_>,windings:&[[i64;N]],ledger:&ResourceLedger,delta_at:impl Fn(usize)->[i64;N],
) -> Result<()> {
    vertical(g, fragments, arrangement, rotation, ledger, [0i64; N], |id| {
        let delta = delta_at(id);
        (delta != [0; N]).then_some(delta)
    }, |score, delta, crossing| {
        for (value, change) in score.iter_mut().zip(delta) {
            let increment = crossing.checked_mul(change).ok_or_else(capacity_error)?;
            *value = value.checked_add(increment).ok_or_else(capacity_error)?;
        }
        Ok(())
    }, |cycle, score| require(windings.get(cycle) == Some(&score)))
}

/// @brief 按并查得到的真实骨架独立定位下方外扇并做纵向射线查询。
/// @pre 沿用已核环序。active 仅能跳过对本次核验无贡献的原子。
/// @post 每个骨架的绝对初值通过 finish 绑定到实际周期，检查不依赖横射记录。
pub(super) fn vertical<T: Copy, D>(
    g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, arrangement: &Arrangement<'_>,
    rotation: &Rotation<'_>, ledger: &ResourceLedger, zero: T,
    active: impl Fn(usize) -> Option<D>, mut add: impl FnMut(&mut T, D, i64) -> Result<()>,
    mut finish: impl FnMut(usize, T) -> Result<()>,
) -> Result<()> {
    let cancel=g.eval.cancel;
    let points=arrangement.vertices.as_slice();
    let atoms=arrangement.atoms.as_slice();
    let mut sets=Buffer::new(ledger,points.len())?;
    for i in 0..points.len() { sets.push(Set {parent:i,size:1},cancel)?; }
    let sets=sets.as_mut_slice();
    for atom in atoms {
        observe(cancel)?;
        let [u,v]=atom.ends;
        let (mut a,mut b)=(root(sets,u),root(sets,v));
        if a==b { continue; }
        if sets[a].size<sets[b].size {core::mem::swap(&mut a,&mut b);}
        sets[b].parent=a;
        sets[a].size=sets[a].size.checked_add(sets[b].size).ok_or_else(capacity_error)?;
    }
    let mut owners=filled(ledger,points.len(),usize::MAX,cancel)?;
    let mut groups=Buffer::new(ledger,points.len())?;
    let mut lowest:Buffer<'_,usize>=Buffer::new(ledger,0)?;
    let mut bounds:Buffer<'_,[Point;2]>=Buffer::new(ledger,0)?;
    for (vertex,point) in points.iter().copied().enumerate() {
        observe(cancel)?;
        let owner=&mut owners.as_mut_slice()[root(sets,vertex)];
        if *owner==usize::MAX {
            *owner=bounds.push([point;2],cancel)?;
            lowest.push(vertex,cancel)?;
        } else {
            let min=&mut lowest.as_mut_slice()[*owner];
            if g.cmp(point[1],points[*min][1])?==Ordering::Less { *min=vertex; }
            let [low,high]=&mut bounds.as_mut_slice()[*owner];
            for axis in 0..2 {
                if g.cmp(point[axis],low[axis])?==Ordering::Less { low[axis]=point[axis]; }
                if g.cmp(point[axis],high[axis])?==Ordering::Greater { high[axis]=point[axis]; }
            }
        }
        groups.push(*owner,cancel)?;
    }
    drop(owners);
    let count=lowest.len();
    let component_edges=group_atoms(ledger,arrangement,groups.as_slice(),count,cancel)?;
    let [offsets,records]=component_edges.each_ref().map(cosmos_runtime::BudgetedScratch::as_slice);
    let mut expect=filled(ledger,count,zero,cancel)?;
    let carriers=fragments.carriers.as_slice();
    let boxes=bounds.as_slice();
    // 真闭链在其闭包围盒外的绕数为零；只访问盒相交且可能包住锚点的其它骨架。
    visit_closed_bounds(g,boxes,ledger,|g,i,j| {
        for (probe,target) in [(i,j),(j,i)] {
            let point=points[lowest.as_slice()[probe]];
            if !in_box(g,point,boxes[target])? { continue; }
            let score=&mut expect.as_mut_slice()[probe];
            for &id in &records[offsets[target]..offsets[target+1]] {
                observe(cancel)?;
                let atom=atoms[id];
                let Some(item) = active(id) else { continue };
                let (on,crossing)=ray::positive_y(g,carriers[atom.carrier],atom.ends.map(|v|points[v]),point)?;
                require(!on)?;
                add(score, item, crossing)?;
            }
        }
        Ok(())
    })?;
    for (&vertex,&score) in lowest.as_slice().iter().zip(expect.as_slice()) {
        observe(cancel)?;
        // 原子边在各轴单调。最低点处所有实体分支处于闭上半平面，
        // 所以从正 x 开始的已检 CCW 环最后一个分支的左扇区包含负 y 射线。
        let half=*rotation.ring(vertex).last().ok_or_else(rejected)?;
        let cycle=rotation.cycles.as_slice()[half];
        finish(cycle, score)?;
    }
    Ok(())
}
