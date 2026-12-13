use super::*;
use crate::Disk;

/// 圆盘及其圆心按原始出现位置对应。分量与边号均属于借用的连通查询。
pub struct RegionDiskPlacements<'a> {
    pub(super) centers:RegionComponentLocations<'a>,
    kinds:Option<SharedBuffer<u32>>,
}

impl RegionDiskPlacements<'_> {
    pub fn len(&self) -> usize { self.centers.len() }
    pub fn is_empty(&self) -> bool { self.centers.is_empty() }

    /// O(1) 读取整盘分类，越界为 None。
    pub fn get(&self,i:usize) -> Option<DiskPlacement> {
        use DiskPlacement::*;
        Some(match *self.kinds.as_ref()?.as_slice().get(i)? {
            0 => Empty,
            1 => StrictlyInside,
            2 => CoveredWithContact,
            3 => Straddles,
            4 => Touches,
            5 => Disjoint,
            _ => return None,
        })
    }

    /// O(1) 读取圆心位置，含边界上的全部原边。零直径同样可查，越界为 None。
    pub fn center(&self,i:usize) -> Option<Location<'_>> { self.centers.get(i) }
}

impl PublishedRegionConnectivity<'_> {
    /// @brief 一次精确比较一批圆盘与已核材料全部真边界，保留原序及中心编号。
    /// @pre outer 已计入调用方控制。零直径仅定位圆心。
    /// @post 不再借用圆盘数组。与空材料比较时所有正盘分离。
    /// @complexity N 个查询及单调片，K 对异组闭盒。O((N+K) log(N+1))，另计位长和真实命中。
    /// @thread_safety 同步只读。每次调用独享暂存，容量、预算、取消或核验失败均无部分结果。
    pub fn classify_disks(
        &self, disks:&[Disk], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionDiskPlacements<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = budget(self,disks,cancel,outer,WORKING_SET_LIMIT)?;
        execute(self,disks,cancel,&ledger,|| {})
    }
}

use crate::algebraic::general::metric::{self,disk::DiskTest};
use core::cmp::Ordering::{Less,Equal,Greater};

pub(super) fn budget(
    index:&PublishedRegionConnectivity<'_>, disks:&[Disk], cancel:CancellationToken<'_>, outer:u64, limit:u64,
) -> Result<ResourceLedger> {
    budget_for(index,disks,cancel,outer,limit,Query::Placement)
}

pub(super) fn budget_for(
    index:&PublishedRegionConnectivity<'_>, disks:&[Disk], cancel:CancellationToken<'_>, outer:u64, limit:u64,
    query:Query,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    // 单块共享准备已计入通用控制。共同移交的附加责任依实际返回份数计划。
    let transfer = joint_control(index,disks.len(),!matches!(query,Query::Placement))?;
    let extra = size_of::<(
        [Result<RegionDiskPlacements<'_>>;6], [Result<Pending<'_>>;5], [Table<'_>;4],
        [Result<RegionDiskTrace<'_>>;5], [[Option<SharedBuffer<u32>>;3];4],
        [Option<Buffer<'_,[usize;3]>>;3], [Option<disk_audit::Audit<'_, '_>>;3],
        [BudgetedScratch<'_,Point>;3], [BudgetedScratch<'_,Ordering>;3], [BudgetedScratch<'_,[bool;2]>;3],
        [BudgetedBuffer<'_,u32,cosmos_memory::Frozen>;3], [Grid<'_>;2], [DiskTest<'_,'_>;2],
        [Disk;16], [&[Disk];16], [Location<'_>;8], [i64;32], [u32;32], [usize;106],
        [ExactPoint;10], [CancellationToken<'_>;10],
    )>() as u64;
    let rows = match query {
        Query::Placement => 0,
        Query::Trace => disk_hits::control(),
        Query::Gaps(_) => disk_gaps::control(),
        Query::Clearances(_) => return Err(rejected()),
    };
    let fixed = [metric::local_control(),extra,transfer,rows].into_iter()
        .try_fold(outer,|n,x| n.checked_add(x).ok_or_else(capacity_error))?;
    account(index,size_of_val(disks) as u64,cancel,fixed,limit)
}

pub(super) fn execute<'a>(
    index:&'a PublishedRegionConnectivity<'a>, disks:&[Disk], cancel:CancellationToken<'_>,
    ledger:&ResourceLedger, before_commit:impl FnOnce(),
) -> Result<RegionDiskPlacements<'a>> {
    Ok(execute_for(index,disks,cancel,ledger,Query::Placement,before_commit)?.0)
}

pub(super) fn execute_for<'a>(
    index:&'a PublishedRegionConnectivity<'a>, disks:&[Disk], cancel:CancellationToken<'_>,
    ledger:&ResourceLedger, query:Query, before_commit:impl FnOnce(),
) -> Result<(RegionDiskPlacements<'a>,Option<SharedBuffer<u32>>)> {
    let third = !matches!(query,Query::Placement);
    let result = prepare(index,disks,cancel,ledger,query).map_err(cancel_at(ErrorStage::CandidateConstruction))
        .and_then(|pending| {
            before_commit();
            observe_at(cancel,ErrorStage::Commit)?;
            let [words,kinds,extra] = handover(index,disks.len(),third,ledger,pending)?;
            let centers = RegionComponentLocations { _index:index,count:disks.len(),words };
            Ok((RegionDiskPlacements { centers,kinds },extra))
        });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    index:&PublishedRegionConnectivity<'_>, disks:&[Disk], cancel:CancellationToken<'_>, ledger:&'l ResourceLedger,
    query:Query,
) -> Result<Pending<'l>> {
    if matches!(query,Query::Clearances(_)) { return Err(rejected()); }
    if disks.is_empty() { return Ok([None,None,None]); }
    let validate = cancel_at(ErrorStage::CandidateValidation);
    if index.piece_count()==0 {
        let output = encode(disks,ledger,cancel,|_,_| Ok(5))?;
        for (d,&kind) in disks.iter().zip(output.as_slice()) {
            observe(cancel).map_err(validate)?;
            require(matches!((d.diameter_nm,kind),(0,0)|(1..,5)))?;
        }
        require(output.as_slice().len()==disks.len())?;
        return Ok([None,Some(output),None]);
    }
    let mut g = Geometry::new(ledger,cancel)?;
    let empty = PublishedAlgebraicRegion::empty();
    let inputs = [index.input,Input::Algebraic(&empty)];
    let (f,split) = source::stage(&mut g,inputs,ledger)?;
    source::verify(&mut g,&f,split,inputs).map_err(validate)?;
    axes::check_support(&mut g,&f).map_err(validate)?;
    let centers = {
        let mut points = BudgetedScratch::try_allocate(ledger,disks.len())?;
        for d in disks { observe(cancel)?; points.push(d.center)?; }
        disk_check::bind(points.as_slice(),disks,cancel).map_err(validate)?;
        prepare_centers(&mut g,&f,index,points.as_slice(),ledger)?
    };
    let table = Table::read(disks.len(),centers.as_slice()).ok_or_else(rejected)?;
    if let Query::Gaps(limit) = query {
        let (output,gaps) = disk_gaps::measure(&mut g,&f,disks,table,limit,ledger)?;
        return Ok([Some(centers),Some(output),Some(gaps)]);
    }
    let grid = Grid::disks(&mut g,&f,disks,ledger)?;
    grid.check_disks(&mut g,&f,disks).map_err(validate)?;
    let mut marks = matches!(query,Query::Trace).then(|| Buffer::new(ledger,0)).transpose()?;
    let output = produce(&g,&f,&grid,disks,table,ledger,marks.as_mut())?;
    let hits = marks.map(|v| disk_hits::freeze(v,disks.len(),ledger,cancel)).transpose()?;
    let audit = hits.as_ref().map(|v| {
        disk_audit::Audit::new(index,disks.len(),v.as_slice(),ledger,cancel)
    }).transpose().map_err(validate)?;
    disk_check::check(&g,&f,&grid,disks,table,output.as_slice(),ledger,audit).map_err(validate)?;
    Ok([Some(centers),Some(output),hits])
}

fn encode<'l>(
    disks:&[Disk], ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
    mut positive:impl FnMut(usize,&Disk)->Result<u32>,
) -> Result<PreparedResult<'l,u32>> {
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(disks.len() as u64)?)?;
    let mut loan = output.loan();
    for (i,d) in disks.iter().enumerate() {
        observe(cancel)?;
        loan.append(if d.diameter_nm==0 { 0 } else { positive(i,d)? })?;
    }
    let frozen = output.freeze(disks.len()).map_err(|(e,_)| e)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}

/// 盘内点必落入保守闭盒。未相遇的片距离严格大于半径，无须按每盘重扫全部边。
fn produce<'l>(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, disks:&[Disk],
    centers:Table<'_>, ledger:&'l ResourceLedger,
    mut marks:Option<&mut Buffer<'l,[usize;3]>>,
) -> Result<PreparedResult<'l,u32>> {
    let cancel = g.eval.cancel;
    let mut minima = filled(ledger,disks.len(),Greater,cancel)?;
    let mut test = DiskTest::new(ledger,cancel)?;
    grid.visit(false,ledger,cancel,|edge,q,_| {
        let value = &mut minima.as_mut_slice()[q];
        let disk = disks[q];
        if disk.diameter_nm!=0 && (marks.is_some() || *value!=Less) {
            let distance = test.project(g,f,edge,disk)?;
            *value = (*value).min(distance);
            if distance!=Greater && let Some(rows) = &mut marks {
                let source = f.pieces.as_slice()[edge].source;
                rows.push([q,source,usize::from(distance==Equal)],cancel)?;
            }
        }
        Ok(())
    })?;
    drop(test);
    classify(disks,centers,minima.as_slice(),ledger,cancel)
}

/// 把原直径的距离序与已核圆心位置合成整盘类别。搜索限值不进入分类。
pub(super) fn classify<'l>(
    disks:&[Disk], centers:Table<'_>, minima:&[Ordering],
    ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<PreparedResult<'l,u32>> {
    require(minima.len()==disks.len())?;
    encode(disks,ledger,cancel,|i,_| {
        let side = centers.get(i).ok_or_else(rejected)?;
        Ok(match (minima[i],side) {
            (Less,_) => 3,
            (Greater,Location::Interior { .. }) => 1,
            (Equal,Location::Interior { .. }) => 2,
            (Equal,Location::Complement { .. }) => 4,
            (Greater,Location::Complement { .. }) => 5,
            (_,Location::Boundary { .. }) => return Err(rejected()),
        })
    })
}
