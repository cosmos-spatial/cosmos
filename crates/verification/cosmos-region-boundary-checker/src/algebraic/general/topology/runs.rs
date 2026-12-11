use super::{Boundary,Coverage,circles};
use crate::algebraic::general::{
    buffer::{Buffer,filled},events::{Arrangement,carrier_order,reverse},generate::Fragments,geometry::Geometry,
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_intersection::try_sort;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

#[derive(Clone,Copy)]
pub(in crate::algebraic::general) struct BoundaryRun {
    pub(in crate::algebraic::general) first:usize,
    pub(in crate::algebraic::general) last:usize,
    pub(in crate::algebraic::general) successor:usize,
    pub(in crate::algebraic::general) walk:usize,
}

pub(in crate::algebraic::general) struct Runs<'l> {
    pub(in crate::algebraic::general) edges:Buffer<'l,BoundaryRun>,
    pub(in crate::algebraic::general) count:usize,
}

impl<'l> Runs<'l> {
    /// @brief 合并只由排列辅助分割引入的二价同载体分点。
    /// @post 保留实际边界分支、载体变化以及整圆的左右规范锚点。
    /// 每条游走从其最小顶点、同点最小真实环序的出边开始。
    /// @complexity H 为半边数、L 为游走数。O(H+Llog(L+1)) 个局部比较和线性存储。
    pub(in crate::algebraic::general) fn coalesce<const N:usize>(
        g:&mut Geometry<'_, '_>,fragments:&Fragments<'_>,a:&Arrangement<'_>,coverage:&Coverage<'_,N>,
        boundary:&Boundary<'_>,ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        let cancel=g.eval.cancel;
        let edges=boundary.edges.as_slice();
        let atoms=a.atoms.as_slice();
        let carriers=fragments.carriers.as_slice();
        let mut degree=filled(ledger,a.vertices.len(),0usize,cancel)?;
        let mut rank=filled(ledger,atoms.len().checked_mul(2).ok_or_else(capacity_error)?,0usize,cancel)?;
        for edge in edges {
            observe(cancel)?;
            for v in atoms[edge.half/2].ends {degree.as_mut_slice()[v]+=1;}
        }
        for (i,&h) in coverage.rotation.outgoing.as_slice().iter().enumerate() {
            observe(cancel)?;
            rank.as_mut_slice()[h]=i;
        }
        let mut retain=filled(ledger,edges.len(),0u8,cancel)?;
        let anchors=circles::full_circle_anchors(g,fragments,a,boundary,ledger)?;
        for e in edges {
            observe(cancel)?;
            let t=edges.get(e.successor).ok_or_else(rejected)?;
            let [a,b]=[atoms[e.half/2],atoms[t.half/2]];
            let end=a.ends[1-e.half%2];
            require(b.ends[t.half%2]==end)?;
            let af=if e.half%2==0 {a.arc} else {a.arc.map(reverse)};
            let bf=if t.half%2==0 {b.arc} else {b.arc.map(reverse)};
            let [c,d]=[carriers[a.carrier],carriers[b.carrier]];
            let necessary=degree.as_slice()[end]!=2 || anchors.as_slice()[end]!=0
                || af.as_ref().map(core::mem::discriminant)!=bf.as_ref().map(core::mem::discriminant)
                || (a.carrier!=b.carrier && carrier_order(g,c,d)?!=Ordering::Equal);
            retain.as_mut_slice()[e.successor]=u8::from(necessary);
        }
        let mut plans=Buffer::new(ledger,boundary.walk_count)?;
        let mut i=0;
        while i<edges.len() {
            observe(cancel)?;
            let walk=edges[i].walk;
            let mut preferred=None;
            while i<edges.len() && edges[i].walk==walk {
                observe(cancel)?;
                if retain.as_slice()[i]!=0 {
                    let half=edges[i].half;
                    let start=atoms[half/2].ends[half%2];
                    let key=(start,rank.as_slice()[half],i);
                    if preferred.is_none_or(|old|key<old) {preferred=Some(key);}
                }
                i+=1;
            }
            plans.push(preferred.ok_or_else(rejected)?,cancel)?;
        }
        try_sort(plans.as_mut_slice(),|a,b|{observe(cancel)?;Ok(a.cmp(b))})?;
        let mut result=Buffer::new(ledger,0)?;
        for (walk,&(_,_,start)) in plans.as_slice().iter().enumerate() {
            observe(cancel)?;
            let initial=result.len();
            let mut first=start;
            loop {
                observe(cancel)?;
                let mut last=first;
                let mut next=edges[last].successor;
                while retain.as_slice()[next]==0 {
                    observe(cancel)?;
                    last=next;
                    next=edges[last].successor;
                }
                let successor=if next==start {initial} else {result.len()+1};
                result.push(BoundaryRun {first,last,successor,walk},cancel)?;
                if next==start {break;}
                first=next;
            }
        }
        Ok(Self {edges:result,count:plans.len()})
    }
}
