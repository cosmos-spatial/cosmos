use super::{SegmentNearestPositions, check::{self, Sample}};
use super::super::{ClearanceParameter, ClearanceSupport, entry, map::{distance, feet}};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{Equal,Less}, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{foot_coordinate, segment_profile::{self, Landmarks, Parameter, Query}};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::DirectedFragment;

/// @brief 发布单个已验直段与闭支撑间全部最近点对的参数化描述。
/// @pre 同一 P0 坐标系，outer 含仍存活的调用侧控制。
/// @post 从原输入核验覆盖及最小性。静止仍保留 [0,1]，错误和取消无部分结果。
/// @complexity 至多十二个阈值事件、五个正距位置，时间及独占字区均有常数界。
pub fn publish_segment_nearest_positions(
    source: [Point; 2], target: ClearanceSupport, cancel: CancellationToken<'_>, outer: u64,
) -> Result<SegmentNearestPositions> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let query = Query::from_support(source,target,0)?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let borrowed = u64::try_from(cancel.borrowed_state_bytes()).map_err(|_| capacity_error())?;
    let ledger = ResourceLedger::new(borrowed,controls(outer)?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    run(query,&ledger,cancel,|| {})
}

pub(in crate::segment_profile) fn sample_controls() -> u64 {
    size_of::<(
        [Result<SegmentNearestPositions>; 10], [Result<Landmarks>; 5], [Sample; 36],
        [Query; 12], [i128; 100], [usize; 128], [Error; 16], [CancellationToken<'_>; 16],
    )>() as u64
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    let fixed = sample_controls();
    let total = [fixed,distance::controls(),feet::controls()].into_iter()
        .try_fold(outer,|a,b| a.checked_add(b).ok_or_else(capacity_error))?;
    entry::controls(total)
}

pub(super) fn run(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<SegmentNearestPositions> {
    let result = solve(query,ledger,cancel);
    ledger.seal()?;
    let result = result?;
    before_commit();
    observe_at(cancel,ErrorStage::Commit)?;
    Ok(result)
}

fn solve(
    query: Query, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<SegmentNearestPositions> {
    let mut result = SegmentNearestPositions::empty(query);
    let [a,b] = query.path();
    if a == b {
        result.push(ratio(0,1),ratio(1,1))?;
        return Ok(result);
    }
    let profile = entry::prepare(query,ledger,cancel)?;
    if !contacts(&profile,&mut result)? {
        positive(query,&mut result,&mut None,ledger,cancel)?;
    }
    require(!result.is_empty())?;
    Ok(result)
}

pub(super) fn contacts(
    profile: &super::super::CheckedProfile, result: &mut SegmentNearestPositions,
) -> Result<bool> {
    // 距离非负且连续。每个等号开段的两端也必须等号，不能把两个孤立接触粘在一起。
    let mut open = None;
    for knot in profile.knots() {
        require(knot.at() != Less && knot.after() != Some(Less))?;
        if knot.at() == Equal {
            let start = open.take().unwrap_or(knot.parameter());
            if knot.after() == Some(Equal) {
                open = Some(start);
            } else {
                result.push(start,knot.parameter())?;
            }
        } else {
            require(open.is_none() && knot.after() != Some(Equal))?;
        }
    }
    require(open.is_none() && result.len() <= 2)?;
    Ok(!result.is_empty())
}

fn ratio(n: i128, q: i128) -> ClearanceParameter { ClearanceParameter(Parameter::ratio(n,q)) }

// 固定目标端点的最近源点必为其截断投影。正距的弧内径向极小还要求
// (P−C)·D=0，圆心情形也在此列。故每个弧圆的获胜位置都是下列有限项之一。
pub(super) fn positive<'l>(
    query: Query, result: &mut SegmentNearestPositions, scratch: &mut Option<BudgetedScratch<'l,u32>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(i128,Sample)> {
    let build = ErrorStage::CandidateConstruction;
    let verify = ErrorStage::CandidateValidation;
    observe_at(cancel,build)?;
    let list = segment_profile::landmarks(query)?;
    observe_at(cancel,verify)?;
    let (q,points) = check::samples(query,&list,cancel)?;
    let target = query.target();
    let mut order = |i: usize,j: usize| {
        let [a,b] = [points[i],points[j]];
        foot_coordinate::compare_projections(
            [a.xy,b.xy],q,[(target,a.kind),(target,b.kind)],
            || distance::words(scratch,ledger,cancel),cancel,
        )
    };
    observe_at(cancel,build)?;
    let mask = segment_profile::minimum_mask(list.len,&mut order).map_err(cancel_at(build))?;
    observe_at(cancel,verify)?;
    check::winners(list.len,mask,order).map_err(cancel_at(verify))?;

    let first = mask.trailing_zeros() as usize;
    if matches!(target,ClearanceSupport::Fragment(DirectedFragment::Segment { .. })) {
        // 同步凸组合仍达值。正距内内点对必平行，可同时沿公共方向平移，
        // 故两个极端位置各有一方在域端，均已由源端或目标端投影覆盖。
        let last = (u8::BITS-1-mask.leading_zeros()) as usize;
        result.push(ratio(list.n[first],q),ratio(list.n[last],q))?;
    } else {
        for (i,&n) in list.n[..list.len].iter().enumerate() {
            if mask & (1 << i) != 0 { result.push(ratio(n,q),ratio(n,q))?; }
        }
    }
    // 仅作跨来源标量比较。完整位置已逐项保留。
    Ok((q,points[first]))
}
