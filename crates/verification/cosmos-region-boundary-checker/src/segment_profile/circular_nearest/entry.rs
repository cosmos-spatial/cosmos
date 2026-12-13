use super::{CircularNearestPositions, scratch::Scratch, directions::{self, Frame, Sample, delta, dot, same}};
use super::super::{ClearanceFootKind::*, ClearanceSupport, map::{distance, feet}, nearest};
use crate::arc_profile;
use crate::clearance_bounds::Source;
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{Equal,Less}, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::{
    arc_profile::{self as circle, CircularSource, Query}, foot_coordinate, segment_profile::minimum_mask,
};
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// @brief 在源行程的真实角域上求单个目标的全部最近位置。
/// @pre 普通有向弧或一周，outer 计入 SDK 尚存活的控制。
/// @post 零距先取全部相交分量。否则按完整驻点集求最小，保留同心连续族和起止时刻。
/// @complexity 至多四图、六个正距时刻，工作区在单调用中分阶段独占。失败不交付。
pub fn publish_circular_nearest_positions(
    source: CircularSource, target: ClearanceSupport, cancel: CancellationToken<'_>, outer: u64,
) -> Result<CircularNearestPositions> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let query = Query::on_path(source,target,0)?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let borrowed = u64::try_from(cancel.borrowed_state_bytes()).map_err(|_| capacity_error())?;
    let ledger = ResourceLedger::new(borrowed,controls(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    run(query,&ledger,cancel,|| {})
}

pub(in crate::segment_profile) fn sample_controls() -> u64 {
    // 弧分段、角域排序、每个方向的足点核销、距离排名依次进行，字区不会重叠。
    size_of::<(
        [Result<CircularNearestPositions>; 10], [Sample; 46], [Scratch<'_, '_>; 4], [Frame; 16], [Query; 12],
        [i128; 196], [i64; 104], [usize; 140], [Error; 18], [CancellationToken<'_>; 16],
    )>() as u64
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    let fixed = sample_controls();
    let total = [fixed,feet::controls(),distance::controls()].into_iter()
        .try_fold(outer,|n,x| n.checked_add(x).ok_or_else(capacity_error))?;
    arc_profile::controls(total)
}

pub(super) fn run(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<CircularNearestPositions> {
    let result = {
        let mut work = Scratch::new(ledger,cancel);
        solve(query,&mut work,cancel).map(|(positions,_)| positions)
    };
    ledger.seal()?;
    let result = result?;
    before_commit();
    observe_at(cancel,ErrorStage::Commit)?;
    Ok(result)
}

/// 单对和批次使用相同的签发依据。None 是已证零距，Some 只提供正距排名用的一项。
pub(super) fn solve(
    query: Query, work: &mut Scratch<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<(CircularNearestPositions,Option<Sample>)> {
    let mut result = CircularNearestPositions::empty(query)?;
    let bounds = Source::circular(query.source())?;
    let zero = match bounds.classify(query.target(),query.threshold())? {
        Some(order) => arc_profile::constant(query,arc_profile::endpoints(query.source())?,order)?,
        None => arc_profile::checked_profile(query,&mut circle::Exact::new(work.roots()?,cancel),cancel)?,
    };
    let mut open = None;
    for knot in zero.knots() {
        require(knot.at() != Less && knot.after() != Some(Less))?;
        if knot.at() == Equal {
            let first = open.take().unwrap_or(knot.parameter());
            if knot.after() == Some(Equal) { open = Some(first); }
            else { result.push(first,knot.parameter())?; }
        } else {
            require(open.is_none() && knot.after() != Some(Equal))?;
        }
    }
    // 非重合支撑至多两次几何相交，若恰在一周出发点相交，另计返回时刻。
    require(open.is_none() && result.len() <= 3)?;
    if !result.is_empty() { return Ok((result,None)); }

    observe_at(cancel,ErrorStage::CandidateConstruction)?;
    let rays = circle::directions(query)?;
    let frame = Frame::new(query.source())?;
    let (items,len) = directions::samples(query,frame,rays,work.roots()?,cancel)?;
    let values = &items[..len];
    let mask = rank(frame,query.target(),values,work,cancel)?;
    components(frame,query.target(),values,mask,&mut result)?;
    require(!result.is_empty())?;
    Ok((result,Some(values[mask.trailing_zeros() as usize])))
}

fn rank(
    frame: Frame, target: ClearanceSupport, values: &[Sample], work: &mut Scratch<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<u8> {
    let build = ErrorStage::CandidateConstruction;
    let verify = ErrorStage::CandidateValidation;
    observe_at(cancel,build)?;
    let words = work.distances()?;
    let r = dot(frame.start,frame.start);
    let mut order = |i: usize,j: usize| {
        let (a,b) = (values[i],values[j]);
        foot_coordinate::compare_directions(
            frame.center,r,[a.ray,b.ray],[(target,a.kind),(target,b.kind)],words,cancel,
        )
    };
    let mask = minimum_mask(values.len(),&mut order).map_err(cancel_at(build))?;
    observe_at(cancel,verify)?;
    nearest::winners(values.len(),mask,order).map_err(cancel_at(verify))?;
    Ok(mask)
}

fn components(
    frame: Frame, target: ClearanceSupport, values: &[Sample], mask: u8,
    result: &mut CircularNearestPositions,
) -> Result<()> {
    let selected = |i: usize| mask & (1 << i) != 0;
    let last = values.len()-1;
    let witness = values[mask.trailing_zeros() as usize];
    // 源心 C 本身是一个固定目标点时，全程距离不超过 R。若最小值已达 R，
    // 每一时刻都取等号。同心整圆的距离也恒定。
    if constant(frame,target,witness) {
        require(mask == (1 << values.len())-1)?;
        return result.push(values[0].t,values[last].t);
    }
    let mut open = None;
    for (i,&item) in values.iter().enumerate() {
        if !selected(i) {
            require(open.is_none())?;
            continue;
        }
        let first = open.take().unwrap_or(item.t);
        if i < last && continues(frame,target,item) {
            require(selected(i+1))?;
            open = Some(first);
        } else {
            result.push(first,item.t)?;
        }
    }
    require(open.is_none())
}

fn constant(frame: Frame, target: ClearanceSupport, item: Sample) -> bool {
    let c = frame.center;
    match target {
        ClearanceSupport::Point(p) => [p.x(),p.y()] == c,
        ClearanceSupport::Circle { center,.. } => [center.x(),center.y()] == c,
        ClearanceSupport::Fragment(Segment { start,end } | Arc { start,end,.. }) => {
            start == c && matches!(item.kind, Start | BothEndpoints | WholeSupport)
                || end == c && matches!(item.kind, End | BothEndpoints | WholeSupport)
        }
    }
}

/// @brief 以真实图参数和同一方向核验的足点类别读取一项全程最小值证据。
/// @pre 有效原弧或整周。数值区由上层本次调用独占。
/// @post None 表示零距支撑相交。正距保留获胜样本自己的参数，连续族不换用其他位置。
/// @complexity 至多四图的零距分段和六个正距候选，不保留行号。
pub(in crate::segment_profile) fn round_sample(
    path: CircularSource, target: ClearanceSupport, work: &mut Scratch<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<Option<(super::super::ClearancePoint, super::super::ClearanceFootKind)>> {
    let query = Query::on_path(path, target, 0)?;
    let (_, best) = solve(query, work, cancel)?;
    Ok(best.map(|s| (super::super::ClearancePoint::on_circular(path, s.t), s.kind)))
}

/// @brief 圆端材料普通交使用截断前的最小距离及所有获胜分量。
/// @pre 闭圆行程有效，直径均为正。两个暂存均由本批独占，根区与角距离区顺序复用。
/// @post 返回中心距相对半径和的关系。仅等号时同时返回本侧是否有非零长度的达值区间。
/// @complexity 至多四张图和六个正距候选。整周出发及返回的两个孤点不粘合成区间。
pub(in crate::segment_profile) fn contact_order<'l>(
    path: CircularSource, target: ClearanceSupport, diameters: [u32; 2], work: &mut Scratch<'l, '_>,
    slot: &mut Option<cosmos_runtime::BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<(core::cmp::Ordering, bool)> {
    let query = Query::on_path(path, target, 0)?;
    let (positions, best) = solve(query, work, cancel)?;
    let Some(sample) = best else {
        // 两个正半径材料的中心支撑已有公共点，必有面积重叠。
        return Ok((Less, false));
    };
    let point = super::super::ClearancePoint::on_circular(path, sample.t);
    let order = distance::radius_order(point, (target, sample.kind), diameters, slot, ledger, cancel)?;
    if order != Equal { return Ok((order, false)); }
    let mut exact = circle::Exact::new(work.roots()?, cancel);
    for run in positions.iter() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let span = directions::compare(run.lower(), run.upper(), &mut exact)?;
        require(span != core::cmp::Ordering::Greater)?;
        if span == Less { return Ok((Equal, true)); }
    }
    Ok((Equal, false))
}

// 同心时两端射线已逐一列为切点。弧内下界由同向径向点取得。
// 只有位于真实的端点射线且沿弧内侧出发，才能从边界向后续区间延伸。
fn continues(frame: Frame, target: ClearanceSupport, item: Sample) -> bool {
    let ClearanceSupport::Fragment(Arc { start,end,center,direction }) = target else { return false; };
    if center != frame.center { return false; }
    use cosmos_intersection::ArcDirection::{Clockwise,Counterclockwise};
    let forward = matches!((direction,frame.direction),
        (Clockwise,Clockwise) | (Counterclockwise,Counterclockwise));
    match item.kind {
        Radial => true,
        Start => forward && same(item.ray,delta(start,center)),
        End => !forward && same(item.ray,delta(end,center)),
        _ => false,
    }
}
