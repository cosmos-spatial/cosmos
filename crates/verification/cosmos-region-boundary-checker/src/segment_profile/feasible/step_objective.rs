//! 冻结步号表上的离散点距离目标。只搜索连续步号段，不逐步遍历。

use super::{FeasibleSteps, NearestSteps, objective_check::verify_projection};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{Equal, Greater, Less}, mem::{size_of, size_of_val}, ops::RangeInclusive};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{Projection, bracket};
use cosmos_runtime::{ResourceLedger, resource_entry_control_cost};

impl FeasibleSteps {
    /// 在可行步号中最小化到给定点的距离。空表返回 None。
    pub fn nearest_to(&self, reference: Point) -> Result<Option<NearestSteps<'_>>> {
        self.nearest_to_with_cancel(reference,CancellationToken::empty())
    }

    /// @brief 求最优离散编号。即使连续最优解中没有等分点，非空步号表也一定达到最小值。
    /// @pre 参考点采用原坐标系。同步调用和返回视图只读借用同一张冻结表。
    /// @post 按原顺序枚举全部最优步号段，静止路径保留全表。失败或取消不发布。
    /// @complexity K 个可行段用 O(log(K+1)) 时间和固定空间，不分配动态暂存。
    pub fn nearest_to_with_cancel(
        &self, reference: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<NearestSteps<'_>>> {
        let ledger = budget(self,cancel)?;
        publish(self,reference,&ledger,cancel,|| {})
    }
}

fn budget(steps: &FeasibleSteps, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let bytes = (size_of_val(steps) as u64).checked_add(steps.words.allocation_bytes())
        .and_then(|n| n.checked_add(cancel.borrowed_state_bytes() as u64)).ok_or_else(capacity_error)?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let local = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [Result<Option<NearestSteps<'_>>>; 10],
        [Result<super::super::ClearanceParameter>; 6], [Projection; 8], [Point; 32],
        [Option<RangeInclusive<u32>>; 12], [i128; 80], [usize; 72], [u32; 72],
        [Error; 18], [CancellationToken<'_>; 14],
    )>() as u64;
    let fixed = [local,shared_query_control_cost::<u64>()?,resource_entry_control_cost::<u64>()?]
        .into_iter().try_fold(0,|sum,n| u64::checked_add(sum,n).ok_or_else(capacity_error))?;
    ResourceLedger::new(bytes,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)
}

fn publish<'a>(
    steps: &'a FeasibleSteps, h: Point, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<Option<NearestSteps<'a>>> {
    let result = solve(steps,h,cancel);
    ledger.seal()?;
    let verified = result?;
    before_commit();
    observe_at(cancel,ErrorStage::Commit)?;
    Ok(verified)
}

fn solve<'a>(
    steps: &'a FeasibleSteps, h: Point, cancel: CancellationToken<'_>,
) -> Result<Option<NearestSteps<'a>>> {
    if steps.is_empty() { return Ok(None); }
    if steps.path[0] == steps.path[1] { return Ok(Some(NearestSteps::stationary(steps,h))); }
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel,stage)?;
    let proposal = bracket(steps.path,h,steps.len(),|i,p| {
        observe_at(cancel,stage)?;
        let segment = steps.get(i).ok_or_else(rejected)?;
        // 回调只读生成端由原坐标给出的截断垂足。两个乘积均小于 2^95。
        let kq = i128::from(*segment.start()).checked_mul(p.d).ok_or_else(rejected)?;
        let nd = p.n.checked_mul(i128::from(steps.q)).ok_or_else(rejected)?;
        Ok(kq.cmp(&nd))
    }).map_err(cancel_at(stage))?;
    observe_at(cancel,ErrorStage::CandidateValidation)?;
    let winners = verify(steps,h,proposal)?;
    Ok(Some(NearestSteps::moving(steps,h,winners)))
}

/// @brief 验证生成端的分界和原段垂足，在一次整数交叉乘尺度上选择最近邻。
/// @pre 非空非静止域。步号段已核实非空、极大且递增，分母 d 为原正等分数。
/// @post 先验分母和分子再乘除。段内垂足只需向下与向上两步，段外只需相邻段端。
/// @complexity O(1) 次定宽整数运算，|kQ−nd| 小于 2^95，独占局部量。
fn verify(steps: &FeasibleSteps, h: Point, proposal: Projection) -> Result<[u32;2]> {
    verify_projection(steps.path,h,proposal)?;
    let Projection { n,q,cut } = proposal;
    require(cut <= steps.len())?;
    let z = n*i128::from(steps.q);
    let scaled = |k: u32| i128::from(k)*q;
    let left = cut.checked_sub(1).map(|i| steps.get(i).ok_or_else(rejected)).transpose()?;
    let right = if cut < steps.len() { Some(steps.get(cut).ok_or_else(rejected)?) } else { None };
    if let Some(l) = &left { require(scaled(*l.start()) < z)?; }
    if let Some(r) = &right { require(scaled(*r.start()) >= z)?; }
    let (a,b) = match (left,right) {
        (Some(l),_) if scaled(*l.end()) >= z => {
            let floor = u32::try_from(z/q).map_err(|_| rejected())?;
            let ceil = floor.checked_add(u32::from(z%q != 0)).ok_or_else(rejected)?;
            require(l.contains(&floor) && l.contains(&ceil))?;
            (floor,ceil)
        }
        (Some(l),Some(r)) => (*l.end(),*r.start()),
        (Some(l),None) => return Ok([*l.end();2]),
        (None,Some(r)) => return Ok([*r.start();2]),
        (None,None) => return Err(rejected()),
    };
    Ok(match (z-scaled(a)).cmp(&(scaled(b)-z)) {
        Less => [a,a],
        Greater => [b,b],
        Equal => [a,b],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{
        ClearanceObstacle, ClearanceRule, ClearanceSupport, publish_segment_obstacle_map,
    };
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_runtime::LedgerState;

    fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,0)).unwrap() }

    fn table() -> FeasibleSteps {
        let target = ClearanceObstacle { support:ClearanceSupport::Point(p(5)), threshold_nm:2 };
        let map = publish_segment_obstacle_map([p(0),p(10)],&[target],CancellationToken::empty(),0).unwrap();
        map.feasible(&[ClearanceRule::AtLeast]).unwrap().step_ranges(10).unwrap()
    }

    #[test]
    fn a_cut_or_projection_from_another_reference_cannot_rank_steps() {
        let steps = table();
        let check = |n,q,cut| verify(&steps,p(5),Projection { n,q,cut });
        assert_eq!(check(50,100,1).unwrap(),[3,7]);
        for (n,q,cut) in [
            (50,100,0),(50,100,2),(50,100,usize::MAX),(30,100,1),(70,100,1),
            (1,2,1),(i128::MAX,i128::MAX,1),(i128::MIN,100,1),
        ] {
            assert_eq!(check(n,q,cut).unwrap_err().code,ErrorCode::CandidateRejected);
        }
    }

    #[test]
    fn step_view_counts_the_frozen_table_and_observes_cancellation_after_sealing() {
        let steps = table();
        let state = CancellationState::new();
        let token = state.token();
        let ledger = budget(&steps,token).unwrap();
        let expected = steps.words.allocation_bytes()
            + (size_of_val(&steps)+token.borrowed_state_bytes()) as u64;
        assert_eq!(ledger.snapshot().borrowed,expected);
        let err = publish(&steps,p(5),&ledger,token,|| {
            assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        let book = ledger.snapshot();
        assert_eq!((book.used,book.pending,book.high_water),(book.exit,0,book.exit+expected));
    }
}
