//! 以闭中心段到全部真边的距离判定圆端材料，首尾定位与原边表同账移交。
use super::*;
use crate::algebraic::general::metric::{self,stroke::StrokeTest,stroke_check::StrokeCheck};
use core::cmp::Ordering::{Less,Equal,Greater};

impl PublishedRegionConnectivity<'_> {
    /// @brief 判定整条圆端材料的相对位置，首尾依原方向分别定位。
    /// @pre outer 含 SDK 控制。正径零长为盘，零径只定位端点。
    /// @post 同步只读并借用本次目录。失败、取消均不返回部分结果。
    /// @complexity N 个请求与单调片、K 对闭盒候选，O((N+K) log(N+1))，精确位长另计。
    pub fn classify_round_segments(
        &self, segments:&[RoundSegment], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionRoundSegmentPlacements<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = budget(self,segments,cancel,outer,WORKING_SET_LIMIT,Query::Placement)?;
        Ok(execute(self,segments,cancel,&ledger,Query::Placement,|| {})?.0)
    }

    /// @brief 追加每一段实际接触或侵入的原边。编号限同一连通查询。
    /// @post 共点处不同原边分别保留，单调辅助切口不造成原号重复。
    /// @complexity H 次真实片命中，附加 O(H log(H+1)) 排序与核销。暂存线性于输入与实际命中。
    /// @thread_safety 同步只读，容量、核验或预算失败均不移交结果。
    pub fn trace_round_segments(
        &self, segments:&[RoundSegment], cancel:CancellationToken<'_>, outer:u64,
    ) -> Result<RegionRoundSegmentTrace<'_>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let ledger = budget(self,segments,cancel,outer,WORKING_SET_LIMIT,Query::Trace)?;
        let (placements,hits) = execute(self,segments,cancel,&ledger,Query::Trace,|| {})?;
        Ok(RegionRoundSegmentTrace { placements,hits })
    }
}

pub(super) fn budget<T:Row>(
    index:&PublishedRegionConnectivity<'_>, segments:&[T], cancel:CancellationToken<'_>,
    outer:u64, limit:u64, query:Query,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let joint = joint_control(index,segments.len(),!matches!(query,Query::Placement))?;
    let extra = size_of::<(
        [Result<RegionRoundSegmentPlacements<'_>>;6], [Result<RegionRoundSegmentTrace<'_>>;6],
        [Result<Pending<'_>>;5], [[Option<SharedBuffer<u32>>;3];4], [Table<'_>;5],
        [Option<Buffer<'_,[usize;3]>>;3], [Option<disk_audit::Audit<'_, '_>>;3],
        [BudgetedScratch<'_,Point>;3], [BudgetedScratch<'_,Ordering>;3], [BudgetedScratch<'_,[bool;2]>;3],
        [BudgetedBuffer<'_,u32,cosmos_memory::Frozen>;3], [Grid<'_>;2],
        [StrokeTest<'_, '_>;2], [StrokeCheck<'_, '_>;2], [RoundSegment;18], [&[RoundSegment];14],
        [Location<'_>;10], [ExactPoint;12], [i128;42], [i64;50], [u32;62], [usize;160],
        [CancellationToken<'_>;14], [Query;8],
    )>() as u64;
    let hits = match query {
        Query::Placement => 0,
        Query::Trace => disk_hits::control(),
        Query::Gaps(_) => stroke_gaps::control(),
        Query::Clearances(_) => nearby::control(),
    };
    let fixed = [metric::local_control(),extra,joint,hits,T::control()].into_iter()
        .try_fold(outer,|v,x| v.checked_add(x).ok_or_else(capacity_error))?;
    account(index,size_of_val(segments) as u64,cancel,fixed,limit)
}

pub(super) fn execute<'a,T:Row>(
    index:&'a PublishedRegionConnectivity<'a>, segments:&[T], cancel:CancellationToken<'_>,
    ledger:&ResourceLedger, query:Query, before_commit:impl FnOnce(),
) -> Result<(RegionRoundSegmentPlacements<'a>,Option<SharedBuffer<u32>>)> {
    let result = prepare(index,segments,cancel,ledger,query).map_err(cancel_at(ErrorStage::CandidateConstruction))
        .and_then(|pending| {
            let count = segments.len().checked_mul(2).ok_or_else(capacity_error)?;
            before_commit();
            observe_at(cancel,ErrorStage::Commit)?;
            let third = !matches!(query,Query::Placement);
            let [words,kinds,extra] = handover(index,segments.len(),third,ledger,pending)?;
            let endpoints = RegionComponentLocations { _index:index,count,words };
            let placements = RegionRoundSegmentPlacements { endpoints,kinds };
            Ok((placements,extra))
        });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l,T:Row>(
    index:&PublishedRegionConnectivity<'_>, segments:&[T], cancel:CancellationToken<'_>,
    ledger:&'l ResourceLedger, query:Query,
) -> Result<Pending<'l>> {
    T::validate(segments,cancel)?;
    if segments.is_empty() { return Ok([None,None,None]); }
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let n = segments.len().checked_mul(2).ok_or_else(capacity_error)?;
    if index.piece_count()==0 {
        let output = encode(segments,ledger,cancel,|_| Ok(5))?;
        require(output.as_slice().len()==segments.len())?;
        for (s,&kind) in segments.iter().zip(output.as_slice()) {
            observe(cancel).map_err(validate)?;
            require(matches!((s.diameter(),kind),(0,0)|(1..,5)))?;
        }
        return Ok([None,Some(output),None]);
    }
    let mut g = Geometry::new(ledger,cancel)?;
    let empty = PublishedAlgebraicRegion::empty();
    let inputs = [index.input,Input::Algebraic(&empty)];
    let (f,split) = source::stage(&mut g,inputs,ledger)?;
    source::verify(&mut g,&f,split,inputs).map_err(validate)?;
    axes::check_support(&mut g,&f).map_err(validate)?;
    let endpoints = {
        let mut points = BudgetedScratch::try_allocate(ledger,n)?;
        for s in segments {
            observe(cancel)?;
            let [a,b] = s.anchors()?;
            points.push(a)?;
            points.push(b)?;
        }
        stroke_check::bind(points.as_slice(),segments,cancel).map_err(validate)?;
        prepare_centers(&mut g,&f,index,points.as_slice(),ledger)?
    };
    let table = Table::read(n,endpoints.as_slice()).ok_or_else(rejected)?;
    if let Query::Clearances(limit) = query {
        let (kinds,rows) = nearby::measure(&mut g,&f,index,segments,table,limit,ledger)?;
        return Ok([Some(endpoints),Some(kinds),Some(rows)]);
    }
    if let Query::Gaps(limit) = query {
        let (kinds,gaps) = stroke_gaps::measure(&mut g,&f,segments,table,limit,ledger)?;
        return Ok([Some(endpoints),Some(kinds),Some(gaps)]);
    }
    let traced = matches!(query,Query::Trace);
    let grid = T::grid(&mut g,&f,segments,0,ledger)?;
    T::cover(&grid,&mut g,&f,segments,0).map_err(validate)?;
    let mut marks = traced.then(|| Buffer::new(ledger,0)).transpose()?;
    let output = produce(&g,&f,&grid,segments,table,ledger,marks.as_mut())?;
    let hits = marks.map(|m| disk_hits::freeze(m,segments.len(),ledger,cancel)).transpose()?;
    let audit = hits.as_ref().map(|v| {
        disk_audit::Audit::new(index,segments.len(),v.as_slice(),ledger,cancel)
    }).transpose().map_err(validate)?;
    stroke_check::check(&g,&f,&grid,segments,table,output.as_slice(),ledger,audit).map_err(validate)?;
    Ok([Some(endpoints),Some(output),hits])
}

fn encode<'l,T:Row>(
    segments:&[T], ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
    mut positive:impl FnMut(usize)->Result<u32>,
) -> Result<PreparedResult<'l,u32>> {
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(segments.len() as u64)?)?;
    let mut loan = output.loan();
    for (i,s) in segments.iter().enumerate() {
        observe(cancel)?;
        loan.append(if s.diameter()==0 { 0 } else { positive(i)? })?;
    }
    let frozen = output.freeze(segments.len()).map_err(|(e,_)| e)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}

/// 无侵入时，开邻域连通且不遇边界，任一支撑点都能判明开侧。
fn produce<'l,T:Row>(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, segments:&[T],
    table:Table<'_>, ledger:&'l ResourceLedger, mut marks:Option<&mut Buffer<'l,[usize;3]>>,
) -> Result<PreparedResult<'l,u32>> {
    let cancel = g.eval.cancel;
    let mut minima = filled(ledger,segments.len(),Greater,cancel)?;
    let mut test = StrokeTest::new(ledger,cancel)?;
    grid.visit(false,ledger,cancel,|edge,q,_| {
        let old = &mut minima.as_mut_slice()[q];
        let s = segments[q];
        if s.diameter()!=0 && (marks.is_some() || *old!=Less) {
            let (cmp,_) = s.produce(&mut test,g,f,edge,None)?;
            *old = (*old).min(cmp);
            if cmp!=Greater && let Some(rows) = &mut marks {
                rows.push([q,f.pieces.as_slice()[edge].source,usize::from(cmp==Equal)],cancel)?;
            }
        }
        Ok(())
    })?;
    drop(test);
    classify(segments,table,minima.as_slice(),ledger,cancel)
}

pub(super) fn classify<'l,T:Row>(
    segments:&[T], table:Table<'_>, minima:&[Ordering],
    ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<PreparedResult<'l,u32>> {
    encode(segments,ledger,cancel,|i| {
        let side = table.get(2*i).ok_or_else(rejected)?;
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
