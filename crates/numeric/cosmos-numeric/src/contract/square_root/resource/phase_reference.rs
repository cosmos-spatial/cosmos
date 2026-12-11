//! 八阶段按真实槽组独立u128列表，不读取新phase_cost函数作expected。
use core::{cmp::Ordering,ops::RangeTo};
use cosmos_foundation::{CancellationState,CancellationToken,Error,Result,error_new_control_cost};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,loan_control_costs,buffer_layout_capacity_control_cost};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,cost::{contract::reference::s,square_root_contract::reference::model as sqrt_model}};
use super::reference::{out_objects,c_objects,round_model,outer_children};
pub(super) fn model()->[u128;11] {
    let sqrt=sqrt_model();let loan=loan_control_costs::<u32>().unwrap();let error=error_new_control_cost().unwrap() as u128;
    let p1=s::<&ResourceLedger>()+s::<&NaturalRef<'_>>()+3*s::<&NaturalCapacity>()+2*s::<BufferLayout<u32>>()+s::<&CancellationState>()+s::<CancellationToken<'_>>();let p2=p1+s::<&NaturalRef<'_>>();
    let pre=3*s::<&[u32]>()+s::<Result<(u64,u64,usize,usize,usize)>>()+s::<(u64,u64,usize,usize,usize)>()+3*s::<usize>();
    let seeded=3*s::<&mut[u32]>()+s::<Result<(usize,usize)>>()+s::<(usize,usize)>()+2*s::<usize>();
    let tp=2*s::<&[u32]>()+s::<RangeTo<usize>>()+s::<Option<&[u32]>>()+2*s::<usize>()+s::<u64>()+s::<&mut[u32]>()+2*s::<&mut usize>()+s::<&mut u64>()+s::<Result<bool>>()+s::<bool>();let tf=tp+s::<bool>();
    let ip=s::<usize>()+s::<u64>()+s::<&mut[u32]>()+2*s::<&mut usize>()+s::<&mut u64>()+s::<Result<bool>>()+s::<bool>();let complete_ip=ip+s::<bool>();
    let kp=4*s::<&[u32]>()+2*s::<RangeTo<usize>>()+2*s::<Option<&[u32]>>()+s::<usize>()+s::<&mut usize>()+s::<Result<Option<Ordering>>>()+s::<Option<Ordering>>();
    let kf=3*s::<&[u32]>()+s::<RangeTo<usize>>()+s::<Option<&[u32]>>()+s::<Result<Ordering>>()+s::<Ordering>()+s::<bool>();
    let partial=s::<Result<BudgetedBuffer<'_,u32,Building>>>()+s::<BudgetedBuffer<'_,u32,Building>>()+s::<&mut BudgetedBuffer<'_,u32,Building>>()+s::<LoanBuffer<'_,u32>>()+s::<&BufferLayout<u32>>()+3*s::<usize>()+s::<bool>()+2*s::<&mut LoanBuffer<'_,u32>>()+2*s::<&LoanBuffer<'_,u32>>()+s::<Result<()>>();
    let clear=s::<usize>()+s::<&mut[u32]>()+s::<&mut usize>()+s::<Result<bool>>()+s::<bool>();
    let fin=5*s::<&mut[u32]>()+s::<Result<(usize,usize)>>()+s::<(usize,usize)>()+2*s::<usize>()+2*s::<u64>()+2*s::<Result<NaturalRef<'_>>>()+s::<NaturalRef<'_>>();
    let ending=s::<Result<Ordering>>()+s::<Error>();let a=out_objects();let c=c_objects();
    let seed_base=p2+a+c+2*pre+s::<bool>()+seeded+ending;
    let held=[p1+a+partial+ending,p1+a+c+pre+clear+ending,seed_base+tp,seed_base+tf+ip,seed_base+tf+complete_ip+kp,seed_base+tf+complete_ip+kf+ip,seed_base+tf+2*complete_ip+kf+ip,p1+a+c+pre+fin+ending];
    let shared=[sqrt.all,loan.fill as u128,loan.mut_slice as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,super::reference::model()[1],error];
    let mut prices=[0_u128;8];for i in 0..8 {let child=if i==0 {[loan.fill as u128,loan.mut_slice as u128,loan.len as u128,buffer_layout_capacity_control_cost::<u32>().unwrap() as u128,super::reference::model()[1],error].into_iter().max().unwrap()}else{shared.into_iter().max().unwrap()};prices[i]=held[i]+child;}
    let mut all=0;for (i,price) in prices.into_iter().enumerate() {let ranges=if i==0||i==1||i==7 {1}else{2};all=all.max(round_model(ranges,&outer_children(price)));}
    [prices[0],prices[1],prices[2],prices[3],prices[4],prices[5],prices[6],prices[7],round_model(1,&[]),round_model(2,&[]),all]
}
