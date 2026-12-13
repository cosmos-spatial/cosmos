//! 从原始圆行程和目标核对候选射线。所有域外排除、接缝归并及排序在检查端执行。

use super::super::{ClearanceFootKind, ClearancePoint, ClearanceSupport, map::feet};
use crate::arc_profile::{self, ArcClearanceParameter as Time};
use crate::error::{cancel_at, observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::ArcDirection::{self, Counterclockwise};
use cosmos_region_boundary::arc_profile::{CircularSource, Exact, Form, Query, Root};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

pub(in crate::segment_profile) type V = [i64; 2];
type P = [i32; 2];

pub(in crate::segment_profile) fn delta(a: P, b: P) -> V { [0,1].map(|i| i64::from(a[i])-i64::from(b[i])) }

pub(in crate::segment_profile) fn dot(a: V, b: V) -> i128 {
    let term = |i: usize| i128::from(a[i])*i128::from(b[i]);
    term(0)+term(1)
}

fn cross(a: V, b: V) -> i128 { dot([-a[1],a[0]],b) }
pub(super) fn same(a: V, b: V) -> bool { cross(a,b) == 0 && dot(a,b) > 0 }

#[derive(Clone, Copy)]
pub(in crate::segment_profile) struct Frame {
    pub center: P,
    pub start: V,
    pub end: V,
    pub direction: ArcDirection,
}

impl Frame {
    pub(in crate::segment_profile) fn new(path: CircularSource) -> Result<Self> {
        match path {
            CircularSource::Traversal(t) => {
                let center = [t.center.x(),t.center.y()];
                let start = delta([t.start.x(),t.start.y()],center);
                Ok(Self { center,start,end:start,direction:t.direction })
            }
            CircularSource::Arc(Arc { start,end,center,direction }) => Ok(Self {
                center,start:delta(start,center),end:delta(end,center),direction,
            }),
            _ => Err(rejected()),
        }
    }

    /// 正向极角在第一个整周内取值。正轴接缝归前图，出发射线直接取时刻零。
    pub(in crate::segment_profile) fn time(self, v: V) -> Time {
        let x = dot(self.start,v);
        let s = if matches!(self.direction,Counterclockwise) { 1 } else { -1 };
        let y = s*cross(self.start,v);
        if y == 0 && x > 0 { return Time { chart:0,root:Root::ratio(0,1) }; }
        let (chart,a,b) = if x >= 0 && y > 0 { (0,x,y) }
            else if x < 0 && y >= 0 { (1,y,-x) }
            else if x <= 0 && y < 0 { (2,-x,-y) }
            else { (3,-y,x) };
        // 图内 a≥0，b>0。b t²+2a t−b=0 的较大根在 (0,1] 内。
        let root = if a == 0 { Root::ratio(1,1) } else {
            Root { form:Form { a:b,b:a,c:-b,h:0,r:1 },branch:1 }
        };
        Time { chart,root }
    }
}

/// 缺席要核为空，必要方向须同向。法向用正交性和有向面积逐一检查。
pub(super) fn verify(center: P, target: ClearanceSupport, rays: [V; 4]) -> Result<()> {
    require(rays.iter().flatten().all(|v| v.unsigned_abs() <= 2_000_000_000))?;
    let [first,last,left,right] = rays;
    let zero = [0,0];
    let aligned = |ray,v| if v == zero { ray == zero } else { same(ray,v) };
    let axis = |o| {
        let v = delta(o,center);
        require(aligned(left,v) && aligned(right,[-v[0],-v[1]]))
    };
    match target {
        ClearanceSupport::Point(p) => {
            require(aligned(first,delta([p.x(),p.y()],center)))?;
            require([last,left,right] == [zero;3])
        }
        ClearanceSupport::Circle { center:o, .. } => {
            require(first == zero && last == zero)?;
            axis([o.x(),o.y()])
        }
        ClearanceSupport::Fragment(f) => {
            let (Segment { start,end } | Arc { start,end,.. }) = f;
            require(aligned(first,delta(start,center)) && aligned(last,delta(end,center)))?;
            match f {
                Arc { center:o, .. } => axis(o),
                Segment { .. } => {
                    let v = delta(end,start);
                    require(dot(left,v) == 0 && cross(v,left) > 0)?;
                    require(dot(right,v) == 0 && cross(v,right) < 0)
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub t: Time,
    pub ray: V,
    pub kind: ClearanceFootKind,
}

pub(in crate::segment_profile) fn compare(x: Time, y: Time, work: &mut Exact<'_, '_>) -> Result<Ordering> {
    match x.chart.cmp(&y.chart) {
        Equal => work.compare(x.root,y.root),
        order => Ok(order),
    }
}

/// @brief 两域端和最多四个辅助方向。未核验的角度与足点类别不交给距离谓词。
/// @pre query 已验证。工作区按序独占，无跨次借用。
/// @post 同一时刻按实值去重。整圆出发与返回分别保留。失败或取消无部分结果。
/// @complexity 固定数量的根比较与方向判号，时间和存储有常数界。
pub(super) fn samples(
    query: Query, frame: Frame, rays: [V; 4], words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<([Sample; 6],usize)> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel,stage)?;
    verify(frame.center,query.target(),rays)?;
    let [start,end] = arc_profile::endpoints(query.source())?;
    let item = |t,ray| Sample { t,ray,kind:ClearanceFootKind::Point };
    let mut items = [item(start,frame.start);6];
    items[1] = item(end,frame.end);
    let mut len = 2;
    let mut sort = |work: &mut Exact<'_, '_>| -> Result<()> {
        for v in rays {
            if v == [0,0] { continue; }
            let t = frame.time(v);
            if compare(t,end,work)? != Less { continue; }
            let mut i = 0;
            while i < len && compare(items[i].t,t,work)? == Less { i += 1; }
            require(i < len && len < items.len())?;
            if compare(items[i].t,t,work)? == Equal { continue; }
            items.copy_within(i..len,i+1);
            items[i] = item(t,v);
            len += 1;
        }
        Ok(())
    };
    sort(&mut Exact::new(words,cancel)).map_err(cancel_at(stage))?;
    for sample in &mut items[..len] {
        let point = ClearancePoint::on_circular(query.source(),sample.t);
        sample.kind = feet::on_ray(point,query.target(),frame.center,sample.ray,words,cancel)
            .map_err(cancel_at(stage))?;
    }
    Ok((items,len))
}
