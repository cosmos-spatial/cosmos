use super::coverage;
use crate::algebraic::general::{
    buffer::Buffer,events::{Arrangement,bounds,intersect_fragments,visit_closed_bounds},
    generate::{Fragment,Fragments},geometry::{Geometry,Point},topology::borrowed_edge,
};
use crate::error::{observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use core::cmp::Ordering;

/// @brief 检查确切配平的来源覆盖，以及实际子片之间不再有未细分的相交和重合。
/// @complexity M 为实原子边数，J 为实际闭盒候选及来源经过数。时间由
/// O((M+J)log(M+1)) 次索引/数值比较和局部位长组成，不对全体边作逐对穷举。
pub(in crate::algebraic::general) fn check(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, a:&Arrangement<'_>,ledger:&ResourceLedger,
) -> Result<()> {
    verify_vertex_order(g,a)?;
    coverage::check(g,f,a,ledger)?;
    geometry(g,f,a,ledger)
}

pub(in crate::algebraic::general) fn check_pair<'l>(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, a:&Arrangement<'_>, split:usize,ledger:&'l ResourceLedger,
) -> Result<BudgetedScratch<'l,[i64;2]>> {
    require(split<=f.pieces.len())?;
    check_roles(g,f,a,ledger,|i|usize::from(i>=split))
}

pub(in crate::algebraic::general) fn check_roles<'l,const N:usize>(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,ledger:&'l ResourceLedger,
    role:impl Fn(usize)->usize,
) -> Result<BudgetedScratch<'l,[i64;N]>> {
    verify_vertex_order(g,a)?;
    let deltas=coverage::roles(g,f,a,ledger,role)?;
    geometry(g,f,a,ledger)?;
    Ok(deltas)
}

/// @brief 每个真实交点在后续二分、邻接和面传播中只能有一个编号。
/// @complexity V 个顶点用 V−1 次相邻精确比较，不需要额外存储。
fn verify_vertex_order(g:&mut Geometry<'_, '_>,a:&Arrangement<'_>)->Result<()> {
    for pair in a.vertices.as_slice().windows(2) {
        observe(g.eval.cancel)?;
        require(g.cmp_point(pair[0],pair[1])?==Ordering::Less)?;
    }
    Ok(())
}

fn geometry(g:&mut Geometry<'_, '_>, f:&Fragments<'_>, a:&Arrangement<'_>,ledger:&ResourceLedger) -> Result<()> {
    let cancel = g.eval.cancel;
    let vertices = a.vertices.as_slice();
    let atoms = a.atoms.as_slice();
    let carriers = f.carriers.as_slice();
    let mut closed = Buffer::new(ledger,atoms.len())?;
    for atom in atoms {
        observe(cancel)?;
        let [u,v] = atom.ends;
        require(u<v && v<vertices.len())?;
        let ends = [vertices[u],vertices[v]];
        let carrier = *carriers.get(atom.carrier).ok_or_else(rejected)?;
        let [h,k,r] = carrier.coefficients();
        for p in ends {
            let get = |value| g.numbers.get(value);
            let on = borrowed_edge(
                &mut g.eval,atom.arc.is_some(),[get(h)?,get(k)?,get(r)?],
                [
                    [get(ends[0][0])?,get(ends[0][1])?],
                    [get(ends[1][0])?,get(ends[1][1])?],
                ],[get(p[0])?,get(p[1])?],
            )?.0;
            require(on)?;
        }
        // 按与 Producer 相反的轴枚举子片。此阶段不读取 Producer 原片候选。
        closed.push(bounds(g,ends)?.map(|[x,y]|[y,x]),cancel)?;
    }
    visit_closed_bounds(g,closed.as_slice(),ledger,|g,i,j| {
        let [u,v] = [atoms[i],atoms[j]];
        let first = Fragment {carrier:u.carrier,endpoints:u.ends.map(|k|vertices[k]),arc:u.arc,source:i};
        let second = Fragment {carrier:v.carrier,endpoints:v.ends.map(|k|vertices[k]),arc:v.arc,source:j};
        let [c,d] = [carriers[u.carrier],carriers[v.carrier]];
        let shared = u.ends.into_iter().filter(|p| v.ends.contains(p)).count();
        if shared==1 && first.arc.is_none() && second.arc.is_none() {
            // 两条不同直线的唯一交点已经由双方端点与载体关联独立核实。
            if crate::algebraic::general::events::carrier_order(g,c,d)?!=Ordering::Equal {return Ok(());}
        }
        if shared == 2 && crate::algebraic::general::events::carrier_order(g,c,d)? == Ordering::Equal {
            return Err(rejected());
        }
        let events = intersect_fragments(g,first,c,second,d)?;
        for (_,point) in events.into_iter().flatten() {
            require(endpoint(g,first.endpoints,point)? && endpoint(g,second.endpoints,point)?)?;
        }
        Ok(())
    })
}

fn endpoint(g:&mut Geometry<'_, '_>,[start,end]:[Point;2],p:Point) -> Result<bool> {
    Ok(g.cmp_point(start,p)?==Ordering::Equal || g.cmp_point(end,p)?==Ordering::Equal)
}
