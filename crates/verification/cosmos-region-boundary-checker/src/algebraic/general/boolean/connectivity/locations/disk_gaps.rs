//! 同一连通查询的原盘位置和真边界距离。限值只作用于量测输出。
use super::*;
use crate::Disk;

/// 与原盘一一对应的有界距离查询。分类和分量仍按原盘解读。
pub struct RegionDiskGaps<'a> {
    placements:RegionDiskPlacements<'a>,
    words:Option<SharedBuffer<u32>>,
    limit_nm:u32,
}

impl<'a> RegionDiskGaps<'a> {
    pub fn placements(&self) -> &RegionDiskPlacements<'a> { &self.placements }
    pub fn limit_nm(&self) -> u32 { self.limit_nm }

    /// O(1) 按原位置读取。超过搜索上限与无点对各有专门结果，越界为 None。
    pub fn get(&self,i:usize) -> Option<DiskBoundaryGap> {
        get(self.placements.len(),&self.words,i)
    }
}

pub(super) fn get(n:usize,words:&Option<SharedBuffer<u32>>,i:usize) -> Option<DiskBoundaryGap> {
    use DiskBoundaryGap::*;
    if i>=n { return None; }
    let Some(storage) = words else { return Some(NoPair); };
    let &[tag,m,..] = storage.as_slice().get(i.checked_mul(2)?..)? else { return None; };
    Some(match tag {
        0 => NoPair,
        1 => ExactNm(m),
        2 => BetweenNm { lower_nm:m },
        3 => BeyondLimit,
        _ => return None,
    })
}

use crate::algebraic::general::metric::disk::DiskTest;
use core::cmp::Ordering::{Greater,Less};

impl PublishedRegionConnectivity<'_> {
    /// @brief 按输入原序给出闭盘到真边界的整数距离位置，保留原盘类别及中心。
    /// @pre outer 已计调用方控制。零直径或空目标无点对。上限可以为零。
    /// @post 非空点对只返回确值、两整数间的严格区间或严格超限。相遇距离为零。
    /// @complexity N 盘及单调片，K 对限值闭盒候选。O((N+K) log(N+1)+K log(L+2))，
    /// 精确位长另计，稠密最坏二次。精确容量、核验、预算和取消失败均无部分结果。
    /// @thread_safety 输入只读，同次查询独占暂存，结果借用当前目录。
    pub fn disk_boundary_gaps(
        &self, disks:&[Disk], limit_nm:u32, cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionDiskGaps<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let query = Query::Gaps(limit_nm);
        let ledger = disks::budget_for(self,disks,cancel,outer,WORKING_SET_LIMIT,query)?;
        let (placements,words) = disks::execute_for(self,disks,cancel,&ledger,query,|| {})?;
        Ok(RegionDiskGaps { placements,words,limit_nm })
    }
}

pub(super) fn control() -> u64 {
    size_of::<(
        [Result<RegionDiskGaps<'_>>;5], [Result<[PreparedResult<'_,u32>;2]>;4],
        [BudgetedScratch<'_,u64>;3], [BudgetedScratch<'_,bool>;4],
        [BudgetedBuffer<'_,u32,cosmos_memory::Frozen>;3], [DiskTest<'_, '_>;2],
        [DiskBoundaryGap;10], [Disk;8], [Query;10], [Location<'_>;4],
        [i128;28], [u64;32], [usize;98], [u32;42], [CancellationToken<'_>;6],
    )>() as u64
}

/// 扩大闭盒只增加候选。闭盘对一条片的实际间距为 max(0,中心距−半径)，
/// 取所有片的最小值等价于取各片有序区间码的最小值。未命中者严格超限。
pub(super) fn measure<'l>(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, disks:&[Disk], centers:Table<'_>, limit:u32,
    ledger:&'l ResourceLedger,
) -> Result<(PreparedResult<'l,u32>,PreparedResult<'l,u32>)> {
    let cancel = g.eval.cancel;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let grid = Grid::expanded(g,f,disks,limit,ledger)?;
    grid.check_expanded(g,f,disks,limit).map_err(validate)?;
    let mut minima = filled(ledger,disks.len(),Greater,cancel)?;
    let mut codes = filled(ledger,disks.len(),2*u64::from(limit)+1,cancel)?;
    let mut test = DiskTest::new(ledger,cancel)?;
    grid.visit(false,ledger,cancel,|edge,q,_| {
        let cmp = &mut minima.as_mut_slice()[q];
        if disks[q].diameter_nm!=0 && *cmp!=Less {
            let (side,code) = test.gap(g,f,edge,disks[q],limit)?;
            *cmp = (*cmp).min(side);
            let slot = &mut codes.as_mut_slice()[q];
            *slot = (*slot).min(code);
        }
        Ok(())
    })?;
    drop(test);
    let kinds = disks::classify(disks,centers,minima.as_slice(),ledger,cancel)?;
    drop(minima);
    let gaps = encode(limit,codes.as_slice(),ledger,cancel,|i| disks[i].diameter_nm)?;
    drop(codes);
    disk_check::check(g,f,&grid,disks,centers,kinds.as_slice(),ledger,None).map_err(validate)?;
    gap_check::verify(g,f,&grid,disks,kinds.as_slice(),gaps.as_slice(),limit,ledger).map_err(validate)?;
    Ok((kinds,gaps))
}

pub(super) fn encode<'l>(
    limit:u32, codes:&[u64], ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
    diameter:impl Fn(usize)->u32,
) -> Result<PreparedResult<'l,u32>> {
    let len = codes.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(len as u64)?)?;
    let mut loan = output.loan();
    for (i,&code) in codes.iter().enumerate() {
        observe(cancel)?;
        let (tag,m) = if diameter(i)==0 { (0,0) }
            else if code>2*u64::from(limit) { (3,0) }
            else {
                let m = u32::try_from(code/2).map_err(|_| capacity_error())?;
                (if code%2==0 { 1 } else { 2 },m)
            };
        loan.append(tag)?;
        loan.append(m)?;
    }
    let frozen = output.freeze(len).map_err(|(e,_)| e)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
