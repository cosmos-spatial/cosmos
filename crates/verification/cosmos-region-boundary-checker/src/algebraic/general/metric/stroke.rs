//! 圆端直段生产侧。以原始 P0 的闭中心段对每条闭片取一对真实最近点。
use super::{Arena,Edge,Feature,Point,Scalar,Search,candidate,disk,feature::Carrier};
use super::super::{generate::Fragments,geometry::Geometry};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Result};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_runtime::ResourceLedger;

pub(in crate::algebraic::general) struct StrokeTest<'l,'c>(pub(super) Search<'l,'c>);

impl<'l,'c> StrokeTest<'l,'c> {
    pub(in crate::algebraic::general) fn new(
        ledger:&'l ResourceLedger, cancel:CancellationToken<'c>,
    ) -> Result<Self> {
        Ok(Self(Search::new(ledger,cancel)?))
    }

    /// @brief 交点优先，否则比较端点投影和内部公法线。
    /// @pre 原片已按真实载体和闭范围核验。正宽零长段按点到片求距。
    /// @post 返回四倍最小平方距与直径平方的序。每对开始前释放旧的候选身份。
    /// @complexity 常数个精确候选。表达式按实际位长计量，同一调用内独占。
    pub(in crate::algebraic::general) fn compare(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, s:RoundSegment,
    ) -> Result<Ordering> {
        Ok(self.projected(g,f,i,s)?.2)
    }

    /// 对同一对片只生成一次最短距离。二分不改动原段分类，阈值在提升后平方。
    pub(in crate::algebraic::general) fn gap(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, s:RoundSegment, limit:u32,
    ) -> Result<(Ordering,u64)> {
        let (w,lhs,cmp) = self.projected(g,f,i,s)?;
        disk::gap_rank(w,lhs,cmp,s.diameter_nm,limit)
    }

    fn projected(
        &mut self, g:&Geometry<'_, '_>, f:&Fragments<'_>, i:usize, s:RoundSegment,
    ) -> Result<(&mut Arena<'l,'c>,Scalar,Ordering)> {
        self.0.clear_pair();
        let w = &mut self.0.scratch;
        let edge = disk::read_edge(w,g,f,i)?;
        let line = segment(w,s)?;
        candidate::visit(&mut self.0,line,Feature::Curve(edge))?;
        let (w,squared) = self.0.best_squared()?;
        let d = i128::from(s.diameter_nm);
        let rhs = Scalar::integer(w,d*d)?;
        let four = Scalar::integer(w,4)?;
        let lhs = squared.mul(w,four)?;
        let cmp = lhs.compare(w,rhs)?;
        Ok((w,lhs,cmp))
    }
}

pub(super) fn segment(w:&mut Arena<'_, '_>,s:RoundSegment) -> Result<Feature> {
    let [a,b] = s.center;
    let [x,y,u,v] = [a.x(),a.y(),b.x(),b.y()].map(i128::from);
    let point = |w:&mut Arena<'_, '_>,a,b| -> Result<Point> {
        Ok([Scalar::integer(w,a)?,Scalar::integer(w,b)?])
    };
    let start = point(w,x,y)?;
    if a==b { return Ok(Feature::Point(start)); }
    let ends = [start,point(w,u,v)?];
    // 输入坐标至多 32 位，叉积和法向在 i128 内精确。载体方程为 ax+by=c。
    let line = [
        Scalar::integer(w,y-v)?,Scalar::integer(w,u-x)?,Scalar::integer(w,y*u-x*v)?,
    ];
    Ok(Feature::Curve(Edge { carrier:Carrier::Line(line),ends }))
}
