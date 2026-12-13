use super::{
    draft::{Draft,Parent},Value,
    super::{boolean::source::bind,buffer::filled,check,generate::{BlockKind,Fragment,Fragments},geometry::{Carrier,Geometry,Point}},
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::PublishedSupport;
use core::cmp::Ordering;

/// @brief 验证整个正向闭块族确实覆盖源线网的逐段闭圆盘邻域。
/// @post 核对实际载体和实根、父弧完整角序、条带及每个源端盘。源方向与支撑记录绑定，
/// 源弧和源线均不作为面积边进入排列。
/// @complexity O(E+V) 记录与有界局部精确谓词，E 为规范边数，V 为必要点数。
pub(super) fn check(
    g:&mut Geometry<'_, '_>,source:&PublishedSupport,twice_radius:u64,[r,rho]:[Value;2],
    draft:&Draft<'_>,ledger:&ResourceLedger,
) -> Result<()> {
    let cancel=g.eval.cancel;
    radius(g,twice_radius,[r,rho])?;
    let f=&draft.blocks;
    require(!f.single_chain && draft.parents.len()==source.edge_count())?;
    check::check_carriers(g,f)?;
    let mut seen=filled(ledger,source.point_count(),false,cancel)?;
    let mut cursor=Blocks::new(f);
    for (id,parent) in draft.parents.as_slice().iter().enumerate() {
        observe(cancel)?;
        let edge=parent.edge;
        bind::legacy(g,source.edge_input(id,cancel)?,edge)?;
        cursor.edge(g,id,parent,draft.arcs.as_slice(),r)?;
        let ids=source.edge(id).ok_or_else(rejected)?.endpoints;
        for (point,center) in ids.into_iter().zip(edge.endpoints) {
            let covered=seen.as_mut_slice().get_mut(point).ok_or_else(rejected)?;
            if !*covered {
                cursor.cap(g,id,point,center,r)?;
                *covered=true;
            }
        }
    }
    cursor.finish(draft.arcs.len())?;
    for chunk in seen.as_slice().chunks(256) {
        observe(cancel)?;
        require(chunk.iter().all(|&b|b))?;
    }
    Ok(())
}

/// 先核对底域，保证读取的常数项确实是整份半径和平方。
pub(super) fn radius(g: &mut Geometry<'_, '_>, twice_radius: u64, [r,rho]: [Value;2]) -> Result<()> {
    g.eval.check_base(&g.numbers,[r,rho],0)?;
    let declared=g.integer(i64::try_from(twice_radius).map_err(|_|capacity_error())?)?;
    require(g.with_base([r,rho,declared],20,|w,[r,rho,d]| {
        let twice=w.add(r,r)?;
        let gap=w.sub(twice,d)?;
        let square=w.mul(r,r)?;
        let equal=w.sub(square,rho)?;
        Ok(w.sign(r)?==Ordering::Greater && w.sign(gap)?==Ordering::Equal && w.sign(equal)?==Ordering::Equal)
    })?)
}

pub(super) struct Blocks<'f,'l> {
    next_arc: usize,
    fragments:&'f Fragments<'l>,
    index:usize,
    next:usize,
}

impl<'f,'l> Blocks<'f,'l> {
    pub(super) fn new(fragments: &'f Fragments<'l>) -> Self {
        Self { fragments, index: 0, next: 0, next_arc: 0 }
    }

    /// 按实际原号核销当前父边、连续的分片范围及各片对应的面积块。
    pub(super) fn edge(
        &mut self, g: &mut Geometry<'_, '_>, id: usize, parent: &Parent, slices: &[Fragment], r: Value,
    ) -> Result<()> {
        let f = self.fragments;
        let edge = parent.edge;
        let [start,end]=parent.range;
        require(start==self.next_arc)?;
        let arcs=slices.get(start..end).ok_or_else(rejected)?;
        self.next_arc=end;
        if let Carrier::Circle {center,rho,..}=edge.carrier {
            check::verify_original(g,f,arcs,edge)?;
            for (offset,&arc) in arcs.iter().enumerate() {
                require(arc.source==id)?;
                for p in arc.endpoints {on_circle(g,center,rho,p)?;}
                let (kind,span)=self.take(g,id)?;
                require(matches!(kind,BlockKind::Sector(n) if n==start+offset))?;
                check::verify_sector(g,f,span,arc,edge,r)?;
            }
        } else {
            require(arcs.is_empty())?;
            let (kind,span)=self.take(g,id)?;
            require(matches!(kind,BlockKind::Strip))?;
            check::verify_strip(g,span,edge,r)?;
        }
        Ok(())
    }

    pub(super) fn cap(
        &mut self, g: &mut Geometry<'_, '_>, id: usize, point: usize, center: Point, r: Value,
    ) -> Result<()> {
        let (kind,span) = self.take(g,id)?;
        require(matches!(kind,BlockKind::Cap(n) if n==point))?;
        check::verify_cap(g,self.fragments,span,center,r)
    }

    pub(super) fn finish(self, arc_count: usize) -> Result<()> {
        require(self.next_arc == arc_count && self.index == self.fragments.blocks.len()
            && self.next == self.fragments.pieces.len())
    }

    fn take(&mut self,g:&mut Geometry<'_, '_>,source:usize)->Result<(BlockKind,&'f [Fragment])> {
        let f=self.fragments;
        let block=f.blocks.as_slice().get(self.index).ok_or_else(rejected)?;
        let [start,end]=block.range;
        require(start==self.next && start<end && block.source==source)?;
        let pieces=f.pieces.as_slice().get(start..end).ok_or_else(rejected)?;
        for piece in pieces {
            observe(g.eval.cancel)?;
            require(piece.source==source)?;
            let carrier=f.carriers.as_slice().get(piece.carrier).ok_or_else(rejected)?;
            require(matches!(carrier,Carrier::Circle{..})==piece.arc.is_some())?;
            for p in piece.endpoints {g.eval.check_base(&g.numbers,p,2)?;}
        }
        check::verify_closed(g,pieces)?;
        self.index+=1;
        self.next=end;
        Ok((block.kind,pieces))
    }
}

pub(super) fn on_circle(g:&mut Geometry<'_, '_>,[h,k]:Point,rho:Value,[x,y]:Point)->Result<()> {
    g.eval.check_base(&g.numbers,[x,y],2)?;
    require(g.with_base([h,k,rho,x,y],27,|w,[h,k,rho,x,y]|{
        let dx=w.sub(x,h)?;
        let dy=w.sub(y,k)?;
        let dx=w.mul(dx,dx)?;
        let dy=w.mul(dy,dy)?;
        let sum=w.add(dx,dy)?;
        let gap=w.sub(sum,rho)?;
        Ok(w.sign(gap)?==Ordering::Equal)
    })?)
}
