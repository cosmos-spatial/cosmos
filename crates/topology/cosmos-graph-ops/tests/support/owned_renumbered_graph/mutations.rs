//! 测试侧朴素旧序数学参考；不调用Producer、Layout分段或新费用组合形成oracle。
use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_runtime::LedgerState;
use super::{fixtures::{self,Input},stage::{self,Mode}};

pub fn packed(input:&Input)->Vec<u64>{
    let n=input.n as usize;let m=input.sources.len();let mut qv=vec![0u64;n];let mut qe=vec![0u64;m];
    for(j,&old)in input.pv.iter().enumerate(){qv[old as usize]=j as u64;}
    for(j,&old)in input.pe.iter().enumerate(){qe[old as usize]=j as u64;}
    let s:Vec<u64>=input.pe.iter().map(|&e|qv[input.sources[e as usize] as usize]).collect();let t:Vec<u64>=input.pe.iter().map(|&e|qv[input.targets[e as usize] as usize]).collect();
    let mut offsets=vec![0u64];let mut ids=vec![];for v in 0..n{for(e,&source)in s.iter().enumerate(){if source==v as u64{ids.push(e as u64);}}offsets.push(ids.len() as u64);}
    let mut words=vec![input.n,m as u64];words.extend(&s);words.extend(&t);words.extend(offsets);words.extend(ids);words.extend([input.r,input.vt.len() as u64,input.et.len() as u64]);words.extend(&input.pv);words.extend(&qv);words.extend(&input.pe);words.extend(&qe);
    words.extend(input.pv.iter().map(|&v|input.vf[v as usize]));words.extend(input.pv.iter().map(|&v|u64::from(input.vp[v as usize])));words.extend(input.pv.iter().map(|&v|if input.vp[v as usize]==1{input.vv[v as usize]}else{0}));
    words.extend(input.pe.iter().map(|&e|input.ef[e as usize]));words.extend(input.pe.iter().map(|&e|u64::from(input.ep[e as usize])));words.extend(input.pe.iter().map(|&e|if input.ep[e as usize]==1{input.ev[e as usize]}else{0}));
    for(order,offsets,targets)in[(&input.pv,&input.vo,&input.vt),(&input.pe,&input.eo,&input.et)]{let mut new_offsets=vec![0u64];let mut new_targets=vec![];for &old in order{new_targets.extend_from_slice(&targets[offsets[old as usize] as usize..offsets[old as usize+1] as usize]);new_offsets.push(new_targets.len() as u64);}words.extend(new_offsets);words.extend(new_targets);}
    words.extend(input.pe.iter().map(|&e|qv[input.er[e as usize] as usize]));words.extend(input.pv.iter().map(|&v|u64::from(input.rp[v as usize])));words.extend(input.pv.iter().map(|&v|if input.rp[v as usize]==1{qe[input.rv[v as usize] as usize]}else{0}));words
}

fn exercise(input:&Input,words:&[u64],mode:Mode)->(cosmos_foundation::Result<()>,cosmos_runtime::LedgerSnapshot){
    let state=CancellationState::new();let b=input.borrowed().unwrap()+8*words.len() as u64;
    let(out,snapshot)=stage::exercise(input,words,mode,b,&state).unwrap();assert_eq!(snapshot.state,LedgerState::Sealed);assert_eq!(snapshot.borrowed,b);assert_eq!(snapshot.used,snapshot.exit);assert_eq!(snapshot.pending,0);(out,snapshot)
}

#[test]
fn final_same_frozen_rejects_wrong_q_and_representative_complete_fields(){
    let input=fixtures::rich();let baseline=packed(&input);assert_eq!(baseline.len(),92);assert_eq!(exercise(&input,&baseline,Mode::Check).0,Ok(()));
    for(index,value)in[(26,2),(42,256),(54,257),(38,31),(42,1),(47,1),(68,1),(70,1),(80,3),(88,3),(15,0),(2,0),(19,3)]{
        let mut bad=baseline.clone();bad[index]=value;assert_eq!(exercise(&input,&bad,Mode::Check).0,Err(Error::new(ErrorCode::CandidateRejected)),"最终字{index}的变异必须被完整Checker拒绝");
    }
    let mut other_p=baseline.clone();other_p[22..26].copy_from_slice(&[0,1,2,3]);assert_eq!(exercise(&input,&other_p,Mode::Check).0,Err(Error::new(ErrorCode::CandidateRejected)));
    let mut tail=baseline.clone();tail.push(0);assert_eq!(exercise(&input,&tail,Mode::Check).0,Err(Error::new(ErrorCode::CandidateRejected)));
    assert_eq!(exercise(&input,&baseline[..1],Mode::Check).0,Err(Error::new(ErrorCode::CandidateRejected)));
}

#[test]
fn original_84_word_red_counterexample_is_rejected_by_complete_checker(){
    // 原RED的空旁列、r=2和84个手写字原样保留；这里只使用真实完整Checker。
    let mut input=fixtures::rich();input.r=2;input.vp=vec![0;4];input.vv=vec![0;4];input.ep=vec![0;4];input.ev=vec![0;4];
    input.vo=vec![0;5];input.vt.clear();input.eo=vec![0;5];input.et.clear();input.er=vec![0;4];input.rp=vec![0;4];input.rv=vec![0;4];
    let bad:[u64;84]=[
        4,4, 3,0,1,1, 3,1,3,3, 0,1,3,3,4, 1,2,3,0, 2,0,0,
        2,0,3,1, 2,3,0,2, 1,3,0,2, 2,0,3,1, 30,10,40,20,
        0,0,0,0, 0,0,0,0, 101,103,100,102, 0,0,0,0, 0,0,0,0,
        0,0,0,0,0, 0,0,0,0,0, 1,1,1,1, 0,0,0,0, 0,0,0,0,
    ];
    let mut correct=bad;correct[26]=1;assert_eq!(packed(&input),correct);
    assert_eq!(exercise(&input,&correct,Mode::Check).0,Ok(()));
    assert_eq!(exercise(&input,&bad,Mode::Check).0,Err(Error::new(ErrorCode::CandidateRejected)));
}

#[test]
fn actual_wrong_request_recovery_final_cancel_and_pending_finish_recovery(){
    let input=fixtures::rich();let words=packed(&input);
    for(mode,code)in[(Mode::WrongRequest,ErrorCode::ContractMismatch),(Mode::FinishCancel,ErrorCode::Cancelled),(Mode::FinishPending,ErrorCode::InternalInvariantViolation)]{
        let(out,snapshot)=exercise(&input,&words,mode);assert_eq!(out,Err(Error::new(code)));assert!(snapshot.high_water<=snapshot.reserved);
    }
}

#[test]
fn same_values_different_source_or_originals_fail_even_empty(){
    use cosmos_graph_schema::*;use cosmos_index::Domain;use cosmos_foundation::CancellationToken;
    let token=CancellationToken::empty();let a=DirectedGraphSource::new(0,&[],&[],token).unwrap();let b=DirectedGraphSource::new(0,&[],&[],token).unwrap();let r=Domain::<OriginalSourceKind>::new(0);let other_r=Domain::<OriginalSourceKind>::new(0);
    let vf=VertexU64PropertyView::from_source(&a,&[],token).unwrap();let vp=PartialVertexU64PropertyView::from_source(&a,&[],&[],token).unwrap();let ef=EdgeU64PropertyView::from_source(&a,&[],token).unwrap();let ep=PartialEdgeU64PropertyView::from_source(&a,&[],&[],token).unwrap();
    let vo=VertexOriginsView::from_source(&a,&r,&[0],&[],token).unwrap();let eo=EdgeOriginsView::from_source(&a,&r,&[0],&[],token).unwrap();let ev=EdgeVertexReferenceView::from_source(&a,&[],token).unwrap();let ve=PartialVertexEdgeReferenceView::from_source(&a,&[],&[],token).unwrap();
    let wrong_source=DirectedRenumberingRequest::from_views(&b,&r,&[],&[],&vf,&vp,&ef,&ep,&vo,&eo,&ev,&ve,token);
    match wrong_source{Err(e)=>assert_eq!(e,Error::new(ErrorCode::ContractMismatch)),Ok(_)=>panic!("不同Source不能借相同长度和值绕过身份")}
    let wrong_r=DirectedRenumberingRequest::from_views(&a,&other_r,&[],&[],&vf,&vp,&ef,&ep,&vo,&eo,&ev,&ve,token);
    match wrong_r{Err(e)=>assert_eq!(e,Error::new(ErrorCode::ContractMismatch)),Ok(_)=>panic!("空R也必须是同一真实域")}
}
