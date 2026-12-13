//! 按输入类型静态选择真实支撑。定位、候选归并、检查与移交协议不随形状改变。
use super::*;
use crate::algebraic::general::metric::{stroke::StrokeTest,stroke_check::StrokeCheck};
use crate::segment_profile::{ClearanceSupport, RoundSupport, round_counts};
use cosmos_pointset_checker::RawPoint32;
use cosmos_support_checker::DirectedFragment::{Arc,Segment};

/// 只在本次连通查询内使用。候选与检查分别读原输入，不能拿生成的端点或原边作原始支撑。
pub(super) trait Row:Copy {
    fn control() -> u64;
    fn validate(items:&[Self],cancel:CancellationToken<'_>) -> Result<()>;
    fn diameter(self) -> u32;
    fn anchors(self) -> Result<[Point;2]>;
    fn bind(self,points:&[Point]) -> Result<()>;
    fn grid<'l>(
        g:&mut Geometry<'_, '_>,f:&Fragments<'_>,items:&[Self],limit:u32,ledger:&'l ResourceLedger,
    ) -> Result<Grid<'l>>;
    fn cover(
        grid:&Grid<'_>,g:&mut Geometry<'_, '_>,f:&Fragments<'_>,items:&[Self],limit:u32,
    ) -> Result<()>;
    fn produce(
        self,test:&mut StrokeTest<'_, '_>,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,limit:Option<u32>,
    ) -> Result<(Ordering,u64)>;
    fn check(
        self,test:&mut StrokeCheck<'_, '_>,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,m:u32,
    ) -> Result<Ordering>;
}

impl Row for RoundSegment {
    fn control() -> u64 { 0 }
    fn validate(_:&[Self],_:CancellationToken<'_>) -> Result<()> { Ok(()) }
    fn diameter(self) -> u32 { self.diameter_nm }
    fn anchors(self) -> Result<[Point;2]> { Ok(self.center) }
    fn bind(self,points:&[Point]) -> Result<()> { require(points==self.center) }

    fn grid<'l>(
        g:&mut Geometry<'_, '_>,f:&Fragments<'_>,items:&[Self],limit:u32,ledger:&'l ResourceLedger,
    ) -> Result<Grid<'l>> {
        if limit==0 { Grid::strokes(g,f,items,ledger) }
        else { Grid::strokes_expanded(g,f,items,limit,ledger) }
    }

    fn cover(
        grid:&Grid<'_>,g:&mut Geometry<'_, '_>,f:&Fragments<'_>,items:&[Self],limit:u32,
    ) -> Result<()> {
        if limit==0 { grid.check_strokes(g,f,items) }
        else { grid.check_strokes_expanded(g,f,items,limit) }
    }

    fn produce(
        self,test:&mut StrokeTest<'_, '_>,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,limit:Option<u32>,
    ) -> Result<(Ordering,u64)> {
        match limit {
            Some(l) => test.gap(g,f,i,self,l),
            None => Ok((test.compare(g,f,i,self)?,0)),
        }
    }

    fn check(
        self,test:&mut StrokeCheck<'_, '_>,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,m:u32,
    ) -> Result<Ordering> {
        if m==0 { test.check(g,f,i,self) } else { test.check_at(g,f,i,self,m) }
    }
}

impl Row for RoundSupport {
    fn control() -> u64 {
        size_of::<(
            [RoundSupport;28],[&[RoundSupport];18],[ClearanceSupport;16],
            [cosmos_region_boundary::clearance_bounds::Bounds;8],[Point;20],[i64;72],[usize;48],
            [i128;32],[u32;32],[CancellationToken<'_>;8],
        )>() as u64 + crate::algebraic::general::metric::round_check::control()
    }

    fn validate(items:&[Self],cancel:CancellationToken<'_>) -> Result<()> {
        round_counts([items,&[]],cancel)?;
        Ok(())
    }

    fn diameter(self) -> u32 { self.diameter_nm }

    fn anchors(self) -> Result<[Point;2]> {
        let point = |[x,y]:[i32;2]| Point::try_from_i32(RawPoint32::new(x,y));
        match self.support {
            ClearanceSupport::Point(p) | ClearanceSupport::Circle { through:p,.. } => Ok([p,p]),
            ClearanceSupport::Fragment(Arc { start,end,.. } | Segment { start,end }) =>
                Ok([point(start)?,point(end)?]),
        }
    }

    fn bind(self,points:&[Point]) -> Result<()> {
        let &[a,b] = points else { return Err(rejected()); };
        match self.support {
            ClearanceSupport::Point(p) => require(p==a && p==b),
            ClearanceSupport::Circle { through,.. } => require(a==through && b==through),
            ClearanceSupport::Fragment(Arc { start,end,.. } | Segment { start,end }) =>
                require([a.x(),a.y()]==start && [b.x(),b.y()]==end),
        }
    }

    fn grid<'l>(
        g:&mut Geometry<'_, '_>,f:&Fragments<'_>,items:&[Self],limit:u32,ledger:&'l ResourceLedger,
    ) -> Result<Grid<'l>> {
        Grid::supports(g,f,items,limit,ledger)
    }

    fn cover(
        grid:&Grid<'_>,g:&mut Geometry<'_, '_>,f:&Fragments<'_>,items:&[Self],limit:u32,
    ) -> Result<()> {
        grid.check_supports(g,f,items,limit)
    }

    fn produce(
        self,test:&mut StrokeTest<'_, '_>,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,limit:Option<u32>,
    ) -> Result<(Ordering,u64)> {
        test.round(g,f,i,self,limit)
    }

    fn check(
        self,test:&mut StrokeCheck<'_, '_>,g:&Geometry<'_, '_>,f:&Fragments<'_>,i:usize,m:u32,
    ) -> Result<Ordering> {
        test.round(g,f,i,self,m)
    }
}
