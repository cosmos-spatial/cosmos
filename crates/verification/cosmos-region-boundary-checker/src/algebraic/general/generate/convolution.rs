//! P0 简单无孔直边的有向圆盘卷积链。
mod shift;

use super::{ArcDirection,BlockKind,Buffer,Carrier,Fragments,Geometry,Ordering,Point};
use crate::{PublishedRegion,PublishedRegionGeometry,error::{observe,rejected}};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

pub(in crate::algebraic::general) fn simple_p0(
    source:&PublishedRegion,ledger:&ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    let n=source.edge_count();
    if n<3 || source.walk_count()!=1 || source.point_count()!=n || source.component_count()!=2 {
        return Ok(false);
    }
    let mut visited=BudgetedScratch::try_allocate_filled(ledger,n,0u8,cancel)?;
    let walk=source.walk(0).ok_or_else(rejected)?;
    if walk.edge_count()!=n {return Ok(false);}
    for i in walk.edges() {
        observe(cancel)?;
        let e=source.edge(i).ok_or_else(rejected)?;
        if !matches!(e.geometry,PublishedRegionGeometry::Segment{..}) {return Ok(false);}
        let start=e.endpoints[0];
        let seen=visited.as_mut_slice().get_mut(start).ok_or_else(rejected)?;
        if *seen!=0 || integer_point(source,start)?.is_none() {return Ok(false);}
        *seen=1;
    }
    Ok(true)
}

#[derive(Clone,Copy)]
struct Side {
    source:usize,
    line:Carrier,
    endpoints:[Point;2],
    end_center:[i64;2],
}

impl<'l> Fragments<'l> {
    /// @brief 在已核单简单直边材料上构造一条精确有向卷积链。
    /// @pre 正半径，源为无孔 P0 简单环且材料在左。
    /// @post 平移至右侧，每顶点用实际 CCW 外法向弧连接。凹角保留长弧。
    /// 右侧矩形和顶点扇区加上原材料构成正覆盖，消去共用边后恰为本链。
    /// @complexity N 为原边数，O(N) 个符号片段、数值槽和实际根式运算。
    pub(super) fn convolve(
        source:&PublishedRegion,radius:u32,g:&mut Geometry<'l, '_>,ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        let mut result=Self {
            carriers:Buffer::new(ledger,0)?,pieces:Buffer::new(ledger,0)?,blocks:Buffer::new(ledger,0)?,
            single_chain:true,
        };
        let cancel=g.eval.cancel;
        let walk=source.walk(0).ok_or_else(rejected)?;
        let mut sides=BudgetedScratch::try_allocate(ledger,walk.edge_count())?;
        let r=g.integer(i64::from(radius))?;
        let rr=super::square_radius(g,r,i128::from(radius)*i128::from(radius))?;
        for i in walk.edges() {
            observe(cancel)?;
            let [a,b]=source.edge(i).ok_or_else(rejected)?.endpoints;
            let a=integer_point(source,a)?.ok_or_else(rejected)?;
            let b=integer_point(source,b)?.ok_or_else(rejected)?;
            let (line,endpoints)=shift::parallel(g,[a,b],radius)?;
            sides.push(Side {source:i,line,endpoints,end_center:b})?;
        }
        for (side,next) in sides.as_slice().iter().zip(sides.as_slice().iter().cycle().skip(1)) {
            observe(cancel)?;
            let begin=result.pieces.len();
            let carrier=result.carriers.push(side.line,cancel)?;
            result.segment(carrier,side.endpoints,side.source,cancel)?;
            result.block(begin,side.source,BlockKind::ParallelSide,cancel)?;
            let ends=[side.endpoints[1],next.endpoints[0]];
            if g.cmp_point(ends[0],ends[1])?==Ordering::Equal {continue;}
            let [x,y]=side.end_center;
            let center=[g.integer(x)?,g.integer(y)?];
            let circle=Carrier::Circle {center,rho:rr,radius:r};
            let carrier=result.carriers.push(circle,cancel)?;
            let (points,count)=g.split_arc(circle,ends,ArcDirection::Counterclockwise)?;
            let begin=result.pieces.len();
            for pair in points[..count].windows(2) {
                result.arc(carrier,[pair[0],pair[1]],ArcDirection::Counterclockwise,side.source,cancel)?;
            }
            result.block(begin,side.source,BlockKind::VertexJoin,cancel)?;
        }
        Ok(result)
    }
}

fn integer_point(source:&PublishedRegion,index:usize)->Result<Option<[i64;2]>> {
    let p=source.point(index).ok_or_else(rejected)?;
    let mut xy=[0;2];
    for (target,c) in xy.iter_mut().zip(p.0) {
        if c.radical().is_some() || c.center().denominator_limbs()!=[1] {return Ok(None);}
        let magnitude=match c.center().numerator_limbs() {
            []=>0,
            &[word] if word<=1_000_000_000=>i64::from(word),
            _=>return Ok(None),
        };
        *target=if matches!(c.center().sign(),IntegerSign::Negative) {-magnitude}else{magnitude};
    }
    Ok(Some(xy))
}
