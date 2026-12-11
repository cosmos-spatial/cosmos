use super::super::{
    buffer::{Buffer,filled},events::Arrangement,generate::Fragments,geometry::Geometry,topology::Coverage,
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use core::cmp::Ordering;

pub(super) const ORIGINAL:usize=usize::MAX;

pub(super) struct Strata<'l> {
    pub(super) curves:BudgetedScratch<'l,bool>,
    pub(super) points:BudgetedScratch<'l,bool>,
}

#[derive(Clone,Copy)]
struct GermRecord {
    vertex:usize,
    block:usize,
    half:usize,
    arrives:bool,
}

/// @brief 从已绑定原片和完整排列核定开边、顶点上的严格禁入覆盖。
/// @pre 受检块是简单内左闭链，原子经过完整，双侧开面覆盖与真实环序已经独立核验。
/// @post 对同一开边比较两侧扣除结果；对同一顶点比较两个扇区的结果，每个块只扣一次。
/// 输出只选真实合法中心，并排除已被更高维结果闭包纳入的胞元。
/// @complexity K 个禁入块实际经过用 O(K log(K+1)) 排序和 O(V+E+K) 控制。
pub(super) fn select<'l>(
    g:&mut Geometry<'_, '_>,f:&Fragments<'_>,a:&Arrangement<'_>,coverage:&Coverage<'_,2>,
    roles:&[usize],ledger:&'l ResourceLedger,
) -> Result<Strata<'l>> {
    let cancel=g.eval.cancel;
    let [mut edge_contacts,mut vertex_contacts]=[
        filled(ledger,a.atoms.len(),[0i64;2],cancel)?,
        filled(ledger,a.vertices.len(),[0i64;2],cancel)?,
    ];
    let halves=a.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut order=filled(ledger,halves,0usize,cancel)?;
    for v in 0..a.vertices.len() {
        observe(cancel)?;
        for (i,&half) in coverage.ring(v).iter().enumerate() {
            observe(cancel)?;
            order.as_mut_slice()[half]=i;
        }
    }
    let mut outgoing=filled(ledger,f.pieces.len(),0usize,cancel)?;
    for (i,piece) in f.pieces.as_slice().iter().enumerate() {
        observe(cancel)?;
        if roles[i]!=ORIGINAL {
            outgoing.as_mut_slice()[i]=usize::from(g.cmp_point(piece.endpoints[0],piece.endpoints[1])?==Ordering::Greater);
        }
    }
    let mut records=Buffer::new(ledger,0)?;
    for occurrence in a.occurrences.as_slice() {
        observe(cancel)?;
        let block=roles[occurrence.fragment];
        if block==ORIGINAL {continue;}
        let side=outgoing.as_slice()[occurrence.fragment];
        let count=&mut edge_contacts.as_mut_slice()[occurrence.atom][side];
        *count=count.checked_add(1).ok_or_else(capacity_error)?;
        let atom=a.atoms.as_slice()[occurrence.atom];
        for (direction,vertex) in atom.ends.into_iter().enumerate() {
            records.push(GermRecord {vertex,block,half:2*occurrence.atom+direction,arrives:direction!=side},cancel)?;
        }
    }
    drop(outgoing);
    sort_contacts(records.as_mut_slice(),cancel)?;
    let mut last=None;
    for pair in records.as_slice().chunks(2) {
        observe(cancel)?;
        let &[outgoing,incoming]=pair else {return Err(rejected());};
        let id=(outgoing.vertex,outgoing.block);
        require(!outgoing.arrives && incoming.arrives && id==(incoming.vertex,incoming.block) && Some(id)!=last)?;
        last=Some(id);
        let [out,enter]=[outgoing.half,incoming.half].map(|h|order.as_slice()[h]);
        require(out!=enter)?;
        let count=&mut vertex_contacts.as_mut_slice()[id.0];
        // 内左简单块在出半边的逆时针侧进入，至反向入射半边退出。
        // 取环最后之后与环第一之后作两个见证扇区，绕过角序原点恰为 out>enter。
        if out>enter {count[0]=count[0].checked_add(1).ok_or_else(capacity_error)?;}
        let first_inside=if out<enter {out==0} else {enter!=0};
        if first_inside {count[1]=count[1].checked_add(1).ok_or_else(capacity_error)?;}
    }
    drop(records);
    drop(order);
    let mut curves=filled(ledger,a.atoms.len(),false,cancel)?;
    let mut covered=filled(ledger,a.vertices.len(),false,cancel)?;
    for (i,atom) in a.atoms.as_slice().iter().enumerate() {
        observe(cancel)?;
        let sides=[coverage.scores(2*i),coverage.scores(2*i+1)];
        let strict=strict_count(sides,edge_contacts.as_slice()[i])?;
        let keeps=sides.iter().any(|&[material,_]|material>0) && strict==0;
        let area=sides.iter().any(|&[material,blocked]|material>0 && blocked==0);
        require(!area || keeps)?;
        curves.as_mut_slice()[i]=keeps && !area;
        if keeps {
            for v in atom.ends {covered.as_mut_slice()[v]=true;}
        }
    }
    let mut points=filled(ledger,a.vertices.len(),false,cancel)?;
    for v in 0..a.vertices.len() {
        observe(cancel)?;
        let ring=coverage.ring(v);
        let first=*ring.first().ok_or_else(rejected)?;
        let last=*ring.last().ok_or_else(rejected)?;
        let strict=strict_count([coverage.scores(last),coverage.scores(first)],vertex_contacts.as_slice()[v])?;
        let mut material=false;
        let mut area=false;
        for &half in ring {
            observe(cancel)?;
            let [p,w]=coverage.scores(half);
            material|=p>0;
            area|=p>0 && w==0;
        }
        let keeps=material && strict==0;
        require(!(area || covered.as_slice()[v]) || keeps)?;
        points.as_mut_slice()[v]=keeps && !area && !covered.as_slice()[v];
    }
    Ok(Strata {curves,points})
}

fn sort_contacts(values:&mut [GermRecord],cancel:CancellationToken<'_>)->Result<()> {
    try_sort(values,|a,b| {
        observe(cancel)?;
        Ok((a.vertex,a.block,a.arrives).cmp(&(b.vertex,b.block,b.arrives)))
    })
}

fn strict_count(scores:[[i64;2];2],contacts:[i64;2])->Result<i64> {
    let [left,right]=scores.map(|[_,w]|w);
    let a=left.checked_sub(contacts[0]).ok_or_else(rejected)?;
    let b=right.checked_sub(contacts[1]).ok_or_else(rejected)?;
    require(a>=0 && a==b)?;
    Ok(a)
}
