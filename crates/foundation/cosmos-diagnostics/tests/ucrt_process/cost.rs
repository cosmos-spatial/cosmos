//! 宿主所有源码对象和真实 Runtime 单一来源费用；独立 u128 检查只属验证设施。

use core::mem::size_of;
use cosmos_foundation::{Error,Result,error_new_control_cost,checked_usize_to_u64_control_cost,checked_u64_binary_control_cost};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use cosmos_diagnostics::{StderrOutcome,stderr_backend_control_cost};
use super::{resource::HostOutput,fixture_error::FixtureError};

const fn s<T>()->Option<u64> {
    let n=size_of::<T>();
    if usize::BITS>64 && n>u64::MAX as usize {None}else{Some(n as u64)}
}
const fn frame(terms:&[(u64,Option<u64>)],children:&[Option<u64>])->Option<u64> {
    let mut sum=0u64;let mut i=0;
    while i<terms.len() {
        let Some(v)=terms[i].1 else{return None;};let Some(v)=terms[i].0.checked_mul(v) else{return None;};
        let Some(v)=sum.checked_add(v) else{return None;};sum=v;i+=1;
    }
    let mut peak=0;i=0;
    while i<children.len(){let Some(v)=children[i] else{return None;};if v>peak{peak=v;}i+=1;}
    sum.checked_add(peak)
}
const fn not_started()->Option<u64> {
    frame(&[(2,s::<Error>()),(1,s::<Option<StderrOutcome>>()),(1,s::<Option<LedgerSnapshot>>()),
        (1,s::<Option<Error>>()),(2,s::<HostOutput>())],&[])
}
const fn finish()->Option<u64> {
    frame(&[(2,s::<Error>()),(1,s::<StderrOutcome>()),(1,s::<&ResourceLedger>()),(1,s::<Result<()>>()),
        (1,s::<LedgerSnapshot>()),(1,s::<Option<StderrOutcome>>()),(1,s::<Option<LedgerSnapshot>>()),
        (1,s::<Option<Error>>()),(2,s::<HostOutput>())],&[])
}
const fn run_frame()->Option<u64> {
    frame(&[(1,s::<&[u8]>()),(4,s::<Error>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(8,s::<u64>()),
        (1,s::<Result<u64>>()),(1,s::<Result<ResourceLedger>>()),(2,s::<ResourceLedger>()),
        (1,s::<&ResourceLedger>()),(1,s::<StderrOutcome>()),(2,s::<HostOutput>())],&[])
}
pub const fn host_static_control_cost()->Option<u64> {
    // 本机 Qlen 的来源与生产标准链相同，按真实类型独立 const 重建。
    let len=frame(&[(1,s::<&[u8]>()),(3,s::<*const[u8]>()),(3,s::<usize>())],&[]);
    frame(&[(1,run_frame())],&[len,checked_usize_to_u64_control_cost(),checked_u64_binary_control_cost(),
        error_new_control_cost(),stderr_backend_control_cost(),not_started(),finish()])
}

pub fn verify()->core::result::Result<(),FixtureError> {
    fn n<T>()->u128 {size_of::<T>() as u128}
    let hn=2*n::<Error>()+n::<Option<StderrOutcome>>()+n::<Option<LedgerSnapshot>>()+n::<Option<Error>>()+2*n::<HostOutput>();
    let hf=2*n::<Error>()+n::<StderrOutcome>()+n::<&ResourceLedger>()+n::<Result<()>>()+n::<LedgerSnapshot>()+
        n::<Option<StderrOutcome>>()+n::<Option<LedgerSnapshot>>()+n::<Option<Error>>()+2*n::<HostOutput>();
    let hr=n::<&[u8]>()+4*n::<Error>()+n::<usize>()+n::<Option<u64>>()+8*n::<u64>()+n::<Result<u64>>()+
        n::<Result<ResourceLedger>>()+2*n::<ResourceLedger>()+n::<&ResourceLedger>()+n::<StderrOutcome>()+2*n::<HostOutput>();
    if not_started().map(u128::from)!=Some(hn) || finish().map(u128::from)!=Some(hf) || run_frame().map(u128::from)!=Some(hr) {return Err(FixtureError::Cost);}
    let actual_children=[Some((n::<&[u8]>()+3*n::<*const[u8]>()+3*n::<usize>()) as u64),checked_usize_to_u64_control_cost(),
        checked_u64_binary_control_cost(),error_new_control_cost(),stderr_backend_control_cost(),Some(hn as u64),Some(hf as u64)];
    let mut max=0u128;
    for value in actual_children {let value=value.ok_or(FixtureError::Cost)? as u128;max=max.max(value);}
    if host_static_control_cost().map(u128::from)!=Some(hr+max) {return Err(FixtureError::Cost);}
    for index in 0..actual_children.len() {
        let mut children=[Some(0);7];children[index]=Some(100000+index as u64);
        if frame(&[(1,run_frame())],&children)!=Some(hr as u64+100000+index as u64){return Err(FixtureError::Cost);}
        children[index]=None;if frame(&[(1,run_frame())],&children).is_some(){return Err(FixtureError::Cost);}
    }
    if frame(&[(0,None)],&[]).is_some() || frame(&[(2,Some(u64::MAX))],&[]).is_some() ||
        frame(&[(1,Some(u64::MAX))],&[Some(1)]).is_some() {return Err(FixtureError::Cost);}
    println!("host-cost verified not_started={hn} finish={hf} run={hr} static={}",hr+max);
    Ok(())
}
