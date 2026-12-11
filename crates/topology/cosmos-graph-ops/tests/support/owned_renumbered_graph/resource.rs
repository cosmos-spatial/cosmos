use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_runtime::{LedgerSnapshot,LedgerState};
use super::{fixtures,cost::host_control_cost,planning::{workspace_plan,dynamic_bound}};

fn rejected(input:&fixtures::Input,available:u64,expected_high:u64){
    let state=CancellationState::new();let b=input.borrowed().unwrap();let e=host_control_cost().unwrap();let plan=workspace_plan(input.n,input.sources.len() as u64,input.vt.len() as u64,input.et.len() as u64).unwrap();let(d,_,_)=dynamic_bound(&plan).unwrap();
    let(out,snap)=input.run(d-available,&state).unwrap();match out{Err(error)=>assert_eq!(error,Error::new(ErrorCode::BudgetExceeded)),Ok(_)=>panic!("预期具名预算拒绝")}
    assert_eq!(snap,LedgerSnapshot{state:LedgerState::Sealed,borrowed:b,exit:e,used:e,pending:0,reserved:b+e+available,high_water:b+e+expected_high,limit:b+e+d});
}

#[test]
fn exact_budget_and_two_distinct_stage_peaks(){
    for input in [fixtures::rich(),fixtures::empty(5),fixtures::long()]{
        let state=CancellationState::new();let b=input.borrowed().unwrap();let e=host_control_cost().unwrap();let plan=workspace_plan(input.n,input.sources.len() as u64,input.vt.len() as u64,input.et.len() as u64).unwrap();let(d,work,publication)=dynamic_bound(&plan).unwrap();
        let(out,snap)=input.run(0,&state).unwrap();let result=out.unwrap_or_else(|e|panic!("{e:?}"));
        assert_eq!(snap,LedgerSnapshot{state:LedgerState::ClosedWithResult,borrowed:b,exit:e,used:e+publication,pending:0,reserved:b+e+d,high_water:b+e+d,limit:b+e+d});
        assert_eq!(d,work.max(publication));drop(result);
    }
}

#[test]
fn first_scratch_and_later_scalar_allocation_failures_seal_after_drop(){
    let input=fixtures::rich();let plan=workspace_plan(4,4,5,3).unwrap();let v=plan.0.allocation_bytes();let e=plan.1.allocation_bytes();
    rejected(&input,v-1,0);
    rejected(&input,v+e-1,v);
    let scratch=v+e+plan.2.allocation_bytes()+plan.3.allocation_bytes()+plan.4.allocation_bytes();
    let base=scratch+plan.9.allocation_layout().allocation_bytes()+2*e;
    rejected(&input,base+2*v-1,base+v);
}

#[test]
fn publication_dominant_empty_case_rejects_shared_control_and_recovers_payload(){
    let input=fixtures::empty(2);let plan=workspace_plan(0,0,0,0).unwrap();let(_,work,publication)=dynamic_bound(&plan).unwrap();
    assert!(publication>work,"实际SharedControlLayout必须满足此具名反例前件");
    rejected(&input,publication-1,work);
}

#[test]
fn invalid_input_tail_is_fully_borrowed_and_worker_failure_is_sealed(){
    let mut input=fixtures::rich();let before=input.borrowed().unwrap();input.targets.push(0);let b=input.borrowed().unwrap();assert_eq!(b,before+8);
    let state=CancellationState::new();let(out,snap)=input.run(0,&state).unwrap();match out{Err(error)=>assert_eq!(error,Error::new(ErrorCode::CandidateRejected)),Ok(_)=>panic!("长度错误不得发布")}
    assert_eq!(snap.state,LedgerState::Sealed);assert_eq!(snap.borrowed,b);assert_eq!(snap.used,snap.exit);assert_eq!(snap.pending,0);assert_eq!(snap.high_water,b+snap.exit);
}
