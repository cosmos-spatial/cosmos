use crate::algebraic::general::{
    buffer::filled,events::{Arrangement,carrier_order,contains,reverse},generate::Fragments,geometry::{Geometry,Point},
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use core::cmp::Ordering;

pub(super) fn check(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,ledger:&ResourceLedger,
) -> Result<()> {
    roles(g,f,a,ledger,|_|0).map(|_:BudgetedScratch<'_,[i64;1]>|())
}

/// @brief 从已绑定来源的实际出现核对完整细分，并独立累加各有序角色的边差。
/// @pre role 在每个片段的几何及其有序来源已经核对后才可使用。
/// @post 两个角色各自按源方向计数，标量总和与原子净出现一致。
pub(super) fn roles<'l,const N:usize>(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,ledger:&'l ResourceLedger,
    role:impl Fn(usize)->usize,
) -> Result<BudgetedScratch<'l,[i64;N]>> {
    let cancel = g.eval.cancel;
    let vertices = a.vertices.as_slice();
    let atoms = a.atoms.as_slice();
    let origins = a.occurrences.as_slice();
    let carriers = f.carriers.as_slice();
    let mut deltas = filled(ledger,atoms.len(),[0i64;N],cancel)?;
    let mut touched = filled(ledger,atoms.len(),0u8,cancel)?;
    let mut next = 0;
    for (i,fragment) in f.pieces.as_slice().iter().enumerate() {
        observe(cancel)?;
        let side=role(i);
        require(side<N)?;
        let [start,end] = fragment.endpoints;
        let start = locate(g,vertices,start)?;
        let end = locate(g,vertices,end)?;
        require(start!=end)?;
        let positive = start<end;
        let step = if positive {1} else {-1};
        let mut last = start.min(end);
        let required_end = start.max(end);
        let mut count = 0;
        while let Some(record) = origins.get(next).filter(|record| record.fragment==i) {
            observe(cancel)?;
            let atom = atoms.get(record.atom).ok_or_else(rejected)?;
            require(atom.ends[0]==last && atom.ends[1]>last && atom.ends[1]<=required_end)?;
            last = atom.ends[1];
            count += 1;
            let direction = if positive {fragment.arc} else {fragment.arc.map(reverse)};
            require(direction.as_ref().map(core::mem::discriminant)==atom.arc.as_ref().map(core::mem::discriminant))?;
            let c = *carriers.get(fragment.carrier).ok_or_else(rejected)?;
            let d = *carriers.get(atom.carrier).ok_or_else(rejected)?;
            require(carrier_order(g,c,d)?==Ordering::Equal)?;
            for &key in &atom.ends {
                require(contains(g,*fragment,c,*vertices.get(key).ok_or_else(rejected)?)?)?;
            }
            let slot = &mut deltas.as_mut_slice()[record.atom][side];
            *slot = slot.checked_add(step).ok_or_else(capacity_error)?;
            touched.as_mut_slice()[record.atom]=1;
            next+=1;
        }
        require(count>0 && last==required_end)?;
    }
    require(next==origins.len())?;
    for (i,atom) in atoms.iter().enumerate() {
        observe(cancel)?;
        let sum=deltas.as_slice()[i].into_iter().try_fold(0i64,i64::checked_add).ok_or_else(capacity_error)?;
        require(touched.as_slice()[i]!=0 && sum==atom.delta)?;
    }
    Ok(deltas)
}

fn locate(g:&mut Geometry<'_, '_>,points:&[Point],point:Point) -> Result<usize> {
    let (mut lo,mut hi)=(0,points.len());
    while lo<hi {
        let mid=lo+(hi-lo)/2;
        match g.cmp_point(points[mid],point)? {
            Ordering::Less=>lo=mid+1,
            Ordering::Greater=>hi=mid,
            Ordering::Equal=>return Ok(mid),
        }
    }
    Err(rejected())
}
