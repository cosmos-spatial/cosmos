use super::{Packed,STRIDE,anchors};
use crate::algebraic::general::{
    buffer::filled, events::{Arrangement,carrier_order,reverse}, generate::Fragments, geometry::{Carrier,Geometry},
    topology::{Boundary,Coverage,Runs,full_circle_anchors,verify_successors},
};
use crate::error::{capacity_error,observe,require};
use cosmos_foundation::Result;
use cosmos_runtime::ResourceLedger;
use cosmos_intersection::try_sort;
use core::cmp::Ordering;

/// @brief 从冻结载荷重读完整数值及游走，核对全部真值跳变边及其方向。
/// Producer 编码的稳定编号不能替代实际载线、圆和精确端点。
pub(super) fn check<const N:usize>(
    packed: Packed<'_>, g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, arrangement: &Arrangement<'_>,
    coverage: &Coverage<'_,N>, boundary: &Boundary<'_>, runs:&Runs<'_>,ledger: &ResourceLedger,
) -> Result<()> {
    let cancel = g.eval.cancel;
    require(packed.len()==runs.edges.len() && packed.walks==runs.count && runs.count==boundary.walk_count)?;
    check_number_partition(packed,ledger,cancel)?;
    let count = arrangement.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut signed = filled(ledger,count,0u8,cancel)?;
    let mut degree=filled(ledger,arrangement.vertices.len(),0usize,cancel)?;
    let original=boundary.edges.as_slice();
    let atoms=arrangement.atoms.as_slice();
    let carriers=fragments.carriers.as_slice();
    let vertices=arrangement.vertices.as_slice();
    let true_next=verify_successors(arrangement,coverage,ledger,cancel)?;
    let full_anchors=full_circle_anchors(g,fragments,arrangement,boundary,ledger)?;
    for half in 0..count {
        observe(cancel)?;
        if coverage.selects(half) {
            for v in atoms[half/2].ends {degree.as_mut_slice()[v]+=1;}
        }
    }
    for (i,expected) in runs.edges.as_slice().iter().enumerate() {
        observe(cancel)?;
        let first=original.get(expected.first).ok_or_else(crate::error::rejected)?.half;
        let last=original.get(expected.last).ok_or_else(crate::error::rejected)?.half;
        let atom=atoms[first/2];
        let carrier=carriers[atom.carrier];
        let directions=if first%2==0 {atom.arc} else {atom.arc.map(reverse)};
        let mut source=expected.first;
        let mut calculations=0;
        loop {
            observe(cancel)?;
            let e=original.get(source).ok_or_else(crate::error::rejected)?;
            require(e.half<count && coverage.selects(e.half) && signed.as_slice()[e.half]==0)?;
            let successor=original.get(e.successor).ok_or_else(crate::error::rejected)?;
            require(true_next.as_slice()[e.half]==successor.half)?;
            signed.as_mut_slice()[e.half]=1;
            let placed=atoms[e.half/2];
            if e.half!=first {
                let direction=if e.half%2==0 {placed.arc} else {placed.arc.map(reverse)};
                require(direction.as_ref().map(core::mem::discriminant)==directions.as_ref().map(core::mem::discriminant))?;
                require(carrier_order(g,carrier,carriers[placed.carrier])?==Ordering::Equal)?;
            }
            if source==expected.last {break;}
            let knot=placed.ends[1-e.half%2];
            require(degree.as_slice()[knot]==2 && full_anchors.as_slice()[knot]==0)?;
            anchors::append(g,&mut calculations,carrier,vertices[knot])?;
            source=e.successor;
        }
        let next_run=runs.edges.as_slice().get(expected.successor).ok_or_else(crate::error::rejected)?;
        let next=original.get(next_run.first).ok_or_else(crate::error::rejected)?.half;
        require(next==true_next.as_slice()[last])?;
        let last_atom=atoms[last/2];
        let next_atom=atoms[next/2];
        let v=last_atom.ends[1-last%2];
        require(v==next_atom.ends[next%2])?;
        if degree.as_slice()[v]==2 && full_anchors.as_slice()[v]==0 {
            require(carrier_order(g,carrier,carriers[next_atom.carrier])?!=Ordering::Equal)?;
        }
        let edge = packed.edge(i)?;
        require(edge.calculations==calculations)?;
        let neighbor = packed.edge(edge.successor)?;
        require(edge.walk==expected.walk && edge.walk==neighbor.walk && edge.successor==expected.successor)?;
        require(edge.arc.as_ref().map(core::mem::discriminant)==directions.as_ref().map(core::mem::discriminant))?;
        for axis in 0..2 {
            let start=vertices[atom.ends[first%2]][axis];
            let end=vertices[atoms[last/2].ends[1-last%2]][axis];
            edge.ends[0][axis].verify_layout()?;
            edge.ends[1][axis].verify_layout()?;
            edge.ends[0][axis].exact_record(g.numbers.get(start)?,cancel)?;
            edge.ends[1][axis].exact_record(g.numbers.get(end)?,cancel)?;
            edge.ends[1][axis].exact_record(neighbor.ends[0][axis],cancel)?;
        }
        for (field,value) in edge.carry.into_iter().zip(carrier.coefficients()) {
            field.verify_layout()?;
            field.exact_record(g.numbers.get(value)?,cancel)?;
        }
        if let Carrier::Circle { radius,.. } = carrier {
            edge.carry[3].verify_layout()?;
            edge.carry[3].exact_record(g.numbers.get(radius)?,cancel)?;
        } else {
            let zero=edge.carry[3];
            zero.check_base()?;
            require(zero.root_count()==0
                && matches!(zero.coefficient(0,0)?.sign,cosmos_numeric::IntegerSign::Zero))?;
        }
    }
    for half in 0..count {
        observe(cancel)?;
        require((signed.as_slice()[half]!=0)==coverage.selects(half))?;
    }
    let (mut walk,mut start)=(0,0);
    for index in 0..packed.len() {
        observe(cancel)?;
        let edge=packed.edge(index)?;
        require(edge.walk==walk)?;
        if edge.successor==start {
            walk+=1;
            start=index+1;
        } else {
            require(edge.successor==index+1)?;
        }
    }
    require(walk==packed.walks && start==packed.len())?;
    Ok(())
}

fn check_number_partition(packed:Packed<'_>,ledger:&ResourceLedger,cancel:cosmos_foundation::CancellationToken<'_>) -> Result<()> {
    let mut refs=crate::algebraic::general::buffer::Buffer::new(ledger,
        packed.len().checked_mul(STRIDE-4).ok_or_else(capacity_error)?)?;
    for record in packed.records.chunks_exact(STRIDE) {refs.extend(&record[3..STRIDE-1],cancel)?;}
    try_sort(refs.as_mut_slice(),|a,b| {observe(cancel)?;Ok(a.cmp(b))})?;
    let mut end=0usize;
    let mut latest=None;
    for &offset in refs.as_slice() {
        observe(cancel)?;
        if Some(offset)==latest {continue;}
        require(offset as usize==end)?;
        let length=packed.numbers.get(end).ok_or_else(crate::error::rejected)?;
        end=end.checked_add(*length as usize+1).ok_or_else(capacity_error)?;
        latest=Some(offset);
    }
    require(end==packed.numbers.len())
}
