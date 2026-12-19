//! 逐片核实完整根序列，另从负法向一侧给出逆扫的有向增量。
use cosmos_region_boundary::line_section::Mark;
use super::{table::{Root, Table}, super::{
    scalar::import, verify_edge::on_arc,
    super::{AlgebraicDistanceSource::Boundary, Arena, Edge, Feature, Point, Scalar, feature::Carrier},
}};
use crate::{PublishedRegionRef, error::{observe, rejected, require}};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, RationalInputLimbs};
use cosmos_runtime::BudgetedScratch;

/// 从大参数向小参数穿越。None 表示该载体根落在闭弧外。
#[derive(Clone,Copy,Default)]
pub(super) struct Change {
    pub(super) winding: i8,
    pub(super) coverage: i8,
}

struct Line {
    origin: Point,
    d: Point,
    normal: Point,
    level: Scalar,
    norm: Scalar,
}

fn dot(w: &mut Arena<'_, '_>, [x,y]: Point, [u,v]: Point) -> Result<Scalar> {
    let [a,b] = [x.mul(w,u)?,y.mul(w,v)?];
    a.add(w,b)
}

impl Line {
    fn read(w: &mut Arena<'_, '_>, [x,y,u,v]: [RationalInputLimbs<'_>;4]) -> Result<Self> {
        let origin = [Scalar([w.rational(x)?,1]),Scalar([w.rational(y)?,1])];
        let d = [Scalar([w.rational(u)?,1]),Scalar([w.rational(v)?,1])];
        let normal = [d[1].neg(w)?,d[0]];
        Ok(Self {origin,d,normal,level:dot(w,normal,origin)?,norm:dot(w,d,d)?})
    }

    fn point(&self, w: &mut Arena<'_, '_>, t: Scalar) -> Result<Point> {
        Ok([t.mul(w,self.d[0])?.add(w,self.origin[0])?,t.mul(w,self.d[1])?.add(w,self.origin[1])?])
    }
}

fn same(w: &mut Arena<'_, '_>, a: Point, b: Point) -> Result<bool> {
    Ok(a[0].compare(w,b[0])? == Equal && a[1].compare(w,b[1])? == Equal)
}

struct Reader<'a,'l> {
    pool: &'a [u32],
    roots: core::slice::Iter<'a,Root>,
    steps: BudgetedScratch<'l,Option<Change>>,
}

impl Reader<'_, '_> {
    // 顺序消费实际根记录，不信任候选声称的片号或计数。缺根和多根均拒绝。
    fn one(
        &mut self, w: &mut Arena<'_, '_>, line: &Line,
        check: impl FnOnce(&mut Arena<'_, '_>,Point) -> Result<Option<Change>>,
    ) -> Result<()> {
        let root = self.roots.next().ok_or_else(rejected)?;
        let mark = w.mark();
        let t = import(w,root.value.words(self.pool)?)?;
        let p = line.point(w,t)?;
        let step = check(w,p)?;
        require(step.is_none() == (root.mark == Mark::Outside))?;
        w.trim(mark);
        self.steps.push(step)
    }

    fn segment(&mut self, w: &mut Arena<'_, '_>, line: &Line, [a,b]: [Point;2]) -> Result<()> {
        let sa = dot(w,line.normal,a)?.compare(w,line.level)?;
        let sb = dot(w,line.normal,b)?.compare(w,line.level)?;
        if sa == sb {
            if sa != Equal { return Ok(()); }
            let [x,y] = [dot(w,line.d,a)?,dot(w,line.d,b)?];
            let order = x.compare(w,y)?;
            require(order != Equal)?;
            let first = if order == Greater {1} else {-1};
            for (actual,coverage) in [(a,first),(b,-first)] {
                self.one(w,line,|w,p| {
                    require(same(w,p,actual)?)?;
                    Ok(Some(Change {winding:0,coverage}))
                })?;
            }
            return Ok(());
        }
        // 端点异侧或恰有一端在轴上。代回两端决定的直线已足以唯一确定交点。
        self.one(w,line,|w,p| {
            let [dx,dy] = [b[0].sub(w,a[0])?,b[1].sub(w,a[1])?];
            let u = p[0].sub(w,a[0])?.mul(w,dy)?;
            let v = p[1].sub(w,a[1])?.mul(w,dx)?;
            require(u.compare(w,v)? == Equal)?;
            let winding = i8::from(sa==Less) - i8::from(sb==Less);
            Ok(Some(Change {winding,coverage:0}))
        })
    }

    /// 判别式只用法向坐标。代回圆方程并核对切向符号，一支只能对应一实根。
    fn circle(&mut self, w: &mut Arena<'_, '_>, line: &Line, edge: Edge) -> Result<()> {
        let Carrier::Circle {center,squared_radius,direction} = edge.carrier else {return Err(rejected())};
        let offset = dot(w,line.normal,center)?.sub(w,line.level)?;
        let bound = squared_radius.mul(w,line.norm)?;
        let branches: &[Ordering] = match offset.square(w)?.compare(w,bound)? {
            Greater => &[],
            Equal => &[Equal],
            Less => &[Less,Greater],
        };
        for &side in branches {
            self.one(w,line,|w,p| {
                let ray = [p[0].sub(w,center[0])?,p[1].sub(w,center[1])?];
                require(dot(w,ray,ray)?.compare(w,squared_radius)? == Equal)?;
                require(dot(w,ray,line.d)?.sign(w)? == side)?;
                if !on_arc(w,center,ray,edge.ends,direction)? { return Ok(None); }
                let [a,b] = edge.ends;
                let derivative = if matches!(direction,ArcDirection::Clockwise) {side.reverse()} else {side};
                let lower = derivative == Equal && offset.sign(w)? == Less;
                let winding = if same(w,a,p)? {
                    -i8::from(derivative == Less || lower)
                } else if same(w,b,p)? {
                    i8::from(derivative == Greater || lower)
                } else {
                    match derivative { Greater => 1, Less => -1, Equal => 0 }
                };
                Ok(Some(Change {winding,coverage:0}))
            })?;
        }
        Ok(())
    }
}

/// @brief 逐片核根并计算负侧有向穿越。边界解码与精确算术沿用受信基础。
/// @complexity 每片至多两根，O(E) 次精确谓词。仅保存每个已核根的穿越与覆盖增量。
pub(super) fn prove<'l>(
    w: &mut Arena<'l,'_>, source: PublishedRegionRef<'_>, inputs: [RationalInputLimbs<'_>;4],
    table: &Table<'_>,
) -> Result<(usize,BudgetedScratch<'l,Option<Change>>)> {
    let n = match source {
        PublishedRegionRef::Legacy(r) => r.edge_count(),
        PublishedRegionRef::Algebraic(r) => r.piece_count(),
    };
    let mark = w.mark();
    let line = Line::read(w,inputs)?;
    let base = w.mark();
    let mut reader = Reader {
        pool: table.words(), roots: table.roots.as_slice().iter(),
        steps: BudgetedScratch::try_allocate(w.ledger,table.roots.len())?,
    };
    for i in 0..n {
        observe(w.cancel)?;
        let Feature::Curve(edge) = Boundary(source).read(i,w)? else {return Err(rejected())};
        match edge.carrier {
            Carrier::Circle {..} => reader.circle(w,&line,edge)?,
            Carrier::Line(_) => reader.segment(w,&line,edge.ends)?,
        }
        w.trim(base);
    }
    require(reader.roots.next().is_none())?;
    w.trim(mark);
    Ok((n,reader.steps))
}
