//! 原始有向弧和整圆参与最近点搜索，不物化加宽区域。对径点允许越出 P0。
use super::{Arena,Edge,Feature,Point,Scalar,candidate,disk,feature::{self,Carrier},stroke::{self,StrokeTest}};
use super::super::{generate::Fragments,geometry::Geometry};
use crate::segment_profile::{ClearanceSupport,RoundSupport};
use core::cmp::Ordering;
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_pointset_checker::{Point as P0,RawPoint32};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_support_checker::DirectedFragment::{Arc,Segment};

fn exact(w:&mut Arena<'_, '_>,[x,y]:[i32;2]) -> Result<Point> {
    Ok([Scalar::integer(w,i128::from(x))?,Scalar::integer(w,i128::from(y))?])
}

impl StrokeTest<'_, '_> {
    /// @brief 对一项原始支撑与一条已核真实闭片求最小平方距。
    /// @pre 原输入包括半径与方向均已通过校验，正直径。整圆取同向两个闭半圆之并。
    /// @post 两个半圆只共用本对的最优值。可选阈值二分在原支撑求距完成后进行。
    /// @complexity 常数个最近点候选和至多 32 步二分，精确位长另计。独占工作区。
    pub(in crate::algebraic::general) fn round(
        &mut self,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,row:RoundSupport,limit:Option<u32>,
    ) -> Result<(Ordering,u64)> {
        self.0.clear_pair();
        let w = &mut self.0.scratch;
        let target = Feature::Curve(disk::read_edge(w,g,f,i)?);
        let mut second = None;
        let support = match row.support {
            ClearanceSupport::Point(p) => Feature::Point(exact(w,[p.x(),p.y()])?),
            ClearanceSupport::Fragment(Segment { start,end }) => {
                let point = |[x,y]:[i32;2]| P0::try_from_i32(RawPoint32::new(x,y));
                let center = [point(start)?,point(end)?];
                stroke::segment(w,RoundSegment { center,diameter_nm:row.diameter_nm })?
            }
            ClearanceSupport::Fragment(Arc { center,start,end,direction }) => {
                let origin = exact(w,center)?;
                let ends = [exact(w,start)?,exact(w,end)?];
                let squared_radius = feature::distance(w,ends[0],origin)?;
                let carrier = Carrier::Circle { center:origin,squared_radius,direction };
                Feature::Curve(Edge { carrier,ends })
            }
            ClearanceSupport::Circle { center,through } => {
                let origin = exact(w,[center.x(),center.y()])?;
                let a = exact(w,[through.x(),through.y()])?;
                let offset = feature::difference(w,origin,a)?;
                let b = feature::sum(w,origin,offset)?;
                let squared_radius = feature::distance(w,a,origin)?;
                let carrier = Carrier::Circle {
                    center:origin,squared_radius,direction:ArcDirection::Counterclockwise,
                };
                second = Some(Feature::Curve(Edge { carrier,ends:[b,a] }));
                Feature::Curve(Edge { carrier,ends:[a,b] })
            }
        };
        candidate::visit(&mut self.0,support,target)?;
        if let Some(other) = second && !self.0.zero() {
            candidate::visit(&mut self.0,other,target)?;
        }
        let (w,squared) = self.0.best_squared()?;
        let d = i128::from(row.diameter_nm);
        let rhs = Scalar::integer(w,d*d)?;
        let four = Scalar::integer(w,4)?;
        let lhs = squared.mul(w,four)?;
        let cmp = lhs.compare(w,rhs)?;
        if let Some(limit) = limit { disk::gap_rank(w,lhs,cmp,row.diameter_nm,limit) }
        else { Ok((cmp,0)) }
    }
}
