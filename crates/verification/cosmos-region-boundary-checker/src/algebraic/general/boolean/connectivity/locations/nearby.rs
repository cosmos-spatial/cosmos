//! 一行对应一次原始出现。每条原边在限距内仅保留一条最小间距记录。
use super::*;
use crate::segment_profile::RoundSupport;

/// 限距内的真实原边。两条原边落入同一开区间不代表等距。
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct RoundSupportBoundaryClearance {
    /// 目标普通区域 edge 号或代数区域 boundary_piece 号。
    pub piece:usize,
    /// 同一真边的两侧归属。
    pub components:RegionPieceComponents,
    /// 只可能是 ExactNm 或 BetweenNm。与原材料相遇为零。
    pub gap:BoundaryGap,
    /// 原边是否有点严格进入输入项内部。单纯接触为假。
    pub enters_interior:bool,
}

/// 逐项限距命中和原始整项分类。编号随本次连通查询有效。
pub struct RegionRoundSupportClearances<'a> {
    placements:RegionRoundSegmentPlacements<'a>,
    words:Option<SharedBuffer<u32>>,
    limit_nm:u32,
}

impl<'a> RegionRoundSupportClearances<'a> {
    pub fn placements(&self) -> &RegionRoundSegmentPlacements<'a> { &self.placements }
    pub fn limit_nm(&self) -> u32 { self.limit_nm }

    /// O(1) 取得该项的命中数。越界 None，零径、空目标或超限为空行。
    pub fn hit_count(&self,q:usize) -> Option<usize> {
        disk_hits::count(self.placements.len(),self.words.as_ref().map(|v| v.as_slice()),q)
    }

    /// 按原边号递增，O(1) 读取行内第 k 项，越界 None。
    pub fn hit(&self,q:usize,k:usize) -> Option<RoundSupportBoundaryClearance> {
        hit_at(self.placements.len(), self.words.as_ref(), q, k, |p| self.placements.endpoints._index.piece(p))
    }

    /// 只按原同次结果移出分类、参考点与命中表，不能从任意三表反向拼装。
    pub(super) fn into_parts(self) -> (RegionRoundSegmentPlacements<'a>, Option<SharedBuffer<u32>>) {
        (self.placements, self.words)
    }
}

/// 借读与自持报告共用冻结表解码。先校验原序位置，再读取该项内的命中。
pub(super) fn hit_at(
    count: usize, words: Option<&SharedBuffer<u32>>, q: usize, k: usize,
    piece_at: impl FnOnce(usize) -> Option<RegionPieceComponents>,
) -> Option<RoundSupportBoundaryClearance> {
    let words = words?.as_slice();
    if k >= disk_hits::count(count, Some(words), q)? { return None; }
    let base = count.checked_add(1)?;
    let row = (words[q] as usize).checked_add(k)?;
    let start = base.checked_add(row.checked_mul(3)?)?;
    let &[source,tag,m,..] = words.get(start..)? else { return None; };
    let piece = source as usize;
    let components = piece_at(piece)?;
    let gap = match tag {
        0|1 => BoundaryGap::ExactNm(m),
        2 => BoundaryGap::BetweenNm { lower_nm:m },
        _ => return None,
    };
    Some(RoundSupportBoundaryClearance { piece, components, gap, enters_interior:tag==0 })
}

impl PublishedRegionConnectivity<'_> {
    /// @brief 保留原始分类，按输入位置、原边编号列出限距内的全部真边与各自净距。
    /// @pre 限值为非负整数纳米，允许零。outer 计门面控制，所有支撑均按原序校验。
    /// @post 单调片归并只取同一原边的最小间距。失败或取消不交付任何一份结果。
    /// @complexity N 项与片、K 候选、H 命中。除定位与位长外，时间
    /// O((N+K) log(N+1)+K log(limit_nm+2)+H log(H+1))，空间 O(N+H) 加定位命中。
    /// @thread_safety 本次工作区独占，原始输入只读，输出借用本次连通目录。
    pub fn round_support_boundary_clearances(
        &self,items:&[RoundSupport],limit_nm:u32,cancel:CancellationToken<'_>,outer:u64,
    ) -> Result<RegionRoundSupportClearances<'_>> {
        let query = Query::Clearances(limit_nm);
        let ledger = supports::admit(self,items,cancel,outer,query)?;
        let (placements,words) = strokes::execute(self,items,cancel,&ledger,query,|| {})?;
        Ok(RegionRoundSupportClearances { placements,words,limit_nm })
    }
}

use crate::algebraic::general::metric::{stroke::StrokeTest,stroke_check::StrokeCheck};
use core::cmp::Ordering::{Greater,Less};

pub(super) fn control() -> u64 {
    size_of::<(
        [Result<RegionRoundSupportClearances<'_>>;6], [Result<[PreparedResult<'_,u32>;2]>;4],
        [Buffer<'_,[usize;3]>;5], [[usize;3];14], [BudgetedScratch<'_,bool>;4],
        [BudgetedBuffer<'_,u32,cosmos_memory::Frozen>;3], [RoundSupportBoundaryClearance;6],
        [StrokeTest<'_, '_>;2], [StrokeCheck<'_, '_>;2], [Query;10], [Location<'_>;4],
        [i128;24], [u64;40], [usize;120], [u32;46], [&[u32];16], [CancellationToken<'_>;10],
    )>() as u64
}

pub(super) fn measure<'l,T:Row>(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, index:&PublishedRegionConnectivity<'_>,
    items:&[T], endpoints:Table<'_>, limit:u32, ledger:&'l ResourceLedger,
) -> Result<(PreparedResult<'l,u32>,PreparedResult<'l,u32>)> {
    let cancel = g.eval.cancel;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let grid = T::grid(g,f,items,limit,ledger)?;
    T::cover(&grid,g,f,items,limit).map_err(validate)?;
    let mut minima = filled(ledger,items.len(),Greater,cancel)?;
    let mut marks = Buffer::new(ledger,0)?;
    let mut test = StrokeTest::new(ledger,cancel)?;
    grid.visit(false,ledger,cancel,|edge,q,_| {
        let item = items[q];
        if item.diameter()==0 { return Ok(()); }
        // 其他片可能命中不同原边，即使已有入侵也必须继续。
        let (cmp,code) = item.produce(&mut test,g,f,edge,Some(limit))?;
        let old = &mut minima.as_mut_slice()[q];
        *old = (*old).min(cmp);
        if code<=2*u64::from(limit) {
            // 按序依次为进入、只触、(0,1)、1、(1,2)、2……，最大为 2L+1。
            let rank = if cmp==Less { 0 } else { code+1 };
            let rank = usize::try_from(rank).map_err(|_| capacity_error())?;
            marks.push([q,f.pieces.as_slice()[edge].source,rank],cancel)?;
        }
        Ok(())
    })?;
    drop(test);
    let kinds = strokes::classify(items,endpoints,minima.as_slice(),ledger,cancel)?;
    drop(minima);
    let rows = freeze(marks,items.len(),ledger,cancel)?;
    stroke_check::check(g,f,&grid,items,endpoints,kinds.as_slice(),ledger,None).map_err(validate)?;
    nearby_check::verify(g,f,&grid,index,items,rows.as_slice(),limit,ledger).map_err(validate)?;
    Ok((kinds,rows))
}

/// 归并前使用受检的宽码；冻结时分别存储原边、标记和 u32 界值，不截断最高位。
fn freeze<'l>(
    mut marks:Buffer<'l,[usize;3]>, n:usize, ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<PreparedResult<'l,u32>> {
    let size = disk_hits::order(&mut marks,cancel)?;
    let len = size.checked_mul(3).and_then(|v| v.checked_add(n))
        .and_then(|v| v.checked_add(1)).ok_or_else(capacity_error)?;
    let mut out = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(len as u64)?)?;
    let mut loan = out.loan();
    let rows = &marks.as_slice()[..size];
    let word = |v:usize| u32::try_from(v).map_err(|_| capacity_error());
    let mut pos = 0;
    for q in 0..n {
        observe(cancel)?;
        loan.append(word(pos)?)?;
        while rows.get(pos).is_some_and(|v| v[0]==q) {
            observe(cancel)?;
            pos += 1;
        }
    }
    require(pos==size)?;
    loan.append(word(pos)?)?;
    for &[_,source,rank] in rows {
        observe(cancel)?;
        let (tag,m) = if rank==0 { (0,0) }
            else if rank%2==1 { (1,rank/2) }
            else { (2,rank/2-1) };
        loan.append(word(source)?)?;
        loan.append(tag)?;
        loan.append(word(m)?)?;
    }
    let frozen = out.freeze(len).map_err(|(e,_)| e)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
