//! 整段有界间距与原始首尾归属，按同一输入位置读取。
use super::*;

/// 闭圆端材料到目标全部真边界的距离在整数纳米刻度上的位置。
pub struct RegionRoundSegmentGaps<'a> {
    pub(super) placements:RegionRoundSegmentPlacements<'a>,
    pub(super) words:Option<SharedBuffer<u32>>,
    pub(super) limit_nm:u32,
}

impl<'a> RegionRoundSegmentGaps<'a> {
    pub fn placements(&self) -> &RegionRoundSegmentPlacements<'a> { &self.placements }
    pub fn limit_nm(&self) -> u32 { self.limit_nm }

    /// 依原序 O(1) 读取。越界 None，无可求距的点对时为 NoPair。
    pub fn get(&self,i:usize) -> Option<BoundaryGap> {
        disk_gaps::get(self.placements.len(),&self.words,i)
    }
}

use crate::algebraic::general::metric::{stroke::StrokeTest,stroke_check::StrokeCheck};
use core::cmp::Ordering::{Greater,Less};

impl PublishedRegionConnectivity<'_> {
    /// @brief 按输入原序给出圆端直段到真边界的整数距离位置，保留原段类别及首尾归属。
    /// @pre outer 已计调用方控制。零直径或空目标无点对。上限可以为零。
    /// @post 非空点对只返回确值、两整数间的严格区间或严格超限。相遇距离为零。
    /// @complexity N 段及单调片，K 对限值闭盒候选。O((N+K) log(N+1)+K log(L+2))，
    /// 精确位长另计，稠密最坏二次。精确容量、核验、预算和取消失败均无部分结果。
    /// @thread_safety 输入只读，同次查询独占暂存，结果借用当前目录。
    pub fn round_segment_boundary_gaps(
        &self, segments:&[RoundSegment], limit_nm:u32, cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionRoundSegmentGaps<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let query = Query::Gaps(limit_nm);
        let ledger = strokes::budget(self,segments,cancel,outer,WORKING_SET_LIMIT,query)?;
        let (placements,words) = strokes::execute(self,segments,cancel,&ledger,query,|| {})?;
        Ok(RegionRoundSegmentGaps { placements,words,limit_nm })
    }
}

pub(super) fn control() -> u64 {
    size_of::<(
        [Result<RegionRoundSegmentGaps<'_>>;5], [Result<[PreparedResult<'_,u32>;2]>;4],
        [BudgetedScratch<'_,u64>;3], [BudgetedScratch<'_,bool>;4],
        [BudgetedBuffer<'_,u32,cosmos_memory::Frozen>;3], [StrokeTest<'_, '_>;2],
        [StrokeCheck<'_, '_>;2],
        [BoundaryGap;10], [RoundSegment;8], [Query;10], [Location<'_>;4],
        [i128;28], [u64;32], [usize;98], [u32;42], [CancellationToken<'_>;6],
    )>() as u64
}

/// 扩大闭盒只增加候选。闭圆端材料对一条片的实际间距为 max(0,支撑到片的距离−半径)，
/// 取所有片的最小值等价于取各片有序区间码的最小值。未命中者严格超限。
pub(super) fn measure<'l,T:Row>(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, segments:&[T], endpoints:Table<'_>, limit:u32,
    ledger:&'l ResourceLedger,
) -> Result<(PreparedResult<'l,u32>,PreparedResult<'l,u32>)> {
    let cancel = g.eval.cancel;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let grid = T::grid(g,f,segments,limit,ledger)?;
    T::cover(&grid,g,f,segments,limit).map_err(validate)?;
    let mut minima = filled(ledger,segments.len(),Greater,cancel)?;
    let mut codes = filled(ledger,segments.len(),2*u64::from(limit)+1,cancel)?;
    let mut test = StrokeTest::new(ledger,cancel)?;
    grid.visit(false,ledger,cancel,|edge,q,_| {
        let cmp = &mut minima.as_mut_slice()[q];
        if segments[q].diameter()!=0 && *cmp!=Less {
            let (side,code) = segments[q].produce(&mut test,g,f,edge,Some(limit))?;
            *cmp = (*cmp).min(side);
            let slot = &mut codes.as_mut_slice()[q];
            *slot = (*slot).min(code);
        }
        Ok(())
    })?;
    drop(test);
    let kinds = strokes::classify(segments,endpoints,minima.as_slice(),ledger,cancel)?;
    drop(minima);
    let gaps = disk_gaps::encode(limit,codes.as_slice(),ledger,cancel,|i| segments[i].diameter())?;
    drop(codes);
    stroke_check::check(g,f,&grid,segments,endpoints,kinds.as_slice(),ledger,None).map_err(validate)?;
    verify(g,f,&grid,segments,kinds.as_slice(),gaps.as_slice(),limit,ledger).map_err(validate)?;
    Ok((kinds,gaps))
}

/// 按冻结的界值重查真实闭支撑，不构造最近点，不调用生产侧整数二分。
pub(super) fn verify<T:Row>(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, segments:&[T], kinds:&[u32],
    words:&[u32], limit:u32, ledger:&ResourceLedger,
) -> Result<()> {
    let mut test = StrokeCheck::new(ledger,g.eval.cancel)?;
    gap_check::bounds(g,f,grid,segments.len(),kinds,words,limit,ledger,
        |i| segments[i].diameter(),|edge,q,m| segments[q].check(&mut test,g,f,edge,m))
}
