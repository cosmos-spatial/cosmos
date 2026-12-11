use super::{
    ArcDirection,BlockKind,Carrier,Fragments,Geometry,Ordering,Point,SourceEdge,Value,original,require,
};
use crate::algebraic::general::generate::simple_p0;
use crate::{PublishedRegion,error::{observe,rejected}};
use cosmos_foundation::Result;
use cosmos_runtime::ResourceLedger;

/// @brief 核对实际卷积链的每个右偏直段及其真实外法线 CCW 连接。
/// @post 全部来源边恰好一次，且输出就是右邻域块抵消内边后的完整有向链。
pub(super) fn verify(
    g:&mut Geometry<'_, '_>,input:&PublishedRegion,radius:u32,r:Value,f:&Fragments<'_>,ledger:&ResourceLedger,
) -> Result<()> {
    let cancel=g.eval.cancel;
    require(radius>0 && simple_p0(input,ledger,cancel)?)?;
    let blocks=f.blocks.as_slice();
    let pieces=f.pieces.as_slice();
    let walk=input.walk(0).ok_or_else(rejected)?;
    let [rr]=g.eval.construct_base(&mut g.numbers,[r],10,|w,[r]|Ok([w.mul(r,r)?]))?;
    let mut end=0;
    for block in blocks {
        observe(cancel)?;
        let [lo,hi]=block.range;
        require(lo==end && lo<hi && hi<=pieces.len())?;
        for piece in &pieces[lo..hi] {
            require(piece.source==block.source)?;
            for p in piece.endpoints {g.eval.check_base(&g.numbers,p,2)?;}
        }
        end=hi;
    }
    require(end==pieces.len())?;
    let mut cursor=0;
    for edge in walk.edges() {
        observe(cancel)?;
        let side=blocks.get(cursor).ok_or_else(rejected)?;
        require(side.source==edge && matches!(side.kind,BlockKind::ParallelSide) && side.range[1]==side.range[0]+1)?;
        let piece=pieces[side.range[0]];
        require(piece.arc.is_none() && matches!(f.carriers.as_slice()[piece.carrier],Carrier::Line(_)))?;
        let expected=SourceEdge::read(input,edge,&mut g.numbers,&mut g.eval)?;
        let [a,b]=expected.endpoints;
        for (anchor,shifted) in expected.endpoints.into_iter().zip(piece.endpoints) {
            require(right_shift(g,a,b,anchor,shifted,r)?)?;
        }
        cursor+=1;
        let join=blocks.get(cursor).filter(|block|matches!(block.kind,BlockKind::VertexJoin));
        if join.is_some() {cursor+=1;}
        let next=blocks.get(cursor%blocks.len()).ok_or_else(rejected)?;
        require(matches!(next.kind,BlockKind::ParallelSide))?;
        let target=pieces[next.range[0]].endpoints[0];
        let source=piece.endpoints[1];
        if g.cmp_point(source,target)?==Ordering::Equal {
            require(join.is_none())?;
        } else {
            let join=join.ok_or_else(rejected)?;
            require(join.source==edge)?;
            let carrier=Carrier::Circle {center:b,rho:rr,radius:r};
            let arc=Some(ArcDirection::Counterclockwise);
            let whole=SourceEdge {carrier,endpoints:[source,target],arc};
            original::verify(g,f,&pieces[join.range[0]..join.range[1]],whole)?;
        }
    }
    require(cursor==blocks.len())
}

fn right_shift(g:&mut Geometry<'_, '_>,[a,b]:Point,[c,d]:Point,[x,y]:Point,[u,v]:Point,r:Value)->Result<bool> {
    g.with_base([a,b,c,d,x,y,u,v,r],70,|w,[a,b,c,d,x,y,u,v,r]| {
        let [ex,ey]=[w.sub(c,a)?,w.sub(d,b)?];
        let [qx,qy]=[w.sub(u,x)?,w.sub(v,y)?];
        let exq=w.mul(ex,qx)?;
        let eyq=w.mul(ey,qy)?;
        let dot=w.add(exq,eyq)?;
        let eqy=w.mul(ex,qy)?;
        let eqx=w.mul(ey,qx)?;
        let cross=w.sub(eqy,eqx)?;
        let x2=w.mul(qx,qx)?;
        let y2=w.mul(qy,qy)?;
        let distance=w.add(x2,y2)?;
        let rr=w.mul(r,r)?;
        let difference=w.sub(distance,rr)?;
        Ok(w.sign(dot)?==Ordering::Equal && w.sign(cross)?==Ordering::Less && w.sign(difference)?==Ordering::Equal)
    })
}
