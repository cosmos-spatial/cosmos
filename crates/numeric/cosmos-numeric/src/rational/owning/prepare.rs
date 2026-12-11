//! 规范化、pack与共享准备的完整生产编排；out归还后才取得control。
use cosmos_foundation::{CancellationToken,Result};
use cosmos_memory::Building;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{IntegerRef,common::observe,rational_normalization_capacity,rational_workspace::split_rational_outputs};
use super::{workspace::{normalization_layouts,normalize_in_workspace},pack::pack_and_check,sealed::PreparedRational};

/// 准备与输入/token无寿命关联的规范有理结果；成功仅借同一ledger。
/// 调用方须覆盖输入及完整控制/动态峰值，worker不建立预算政策或关闭账目。
/// 先取消后规划；合法只读输入可别名，分母零按规范化前件拒绝。
/// scratch真释后pack，out真释后control；所有Err清理本组件取得的owner。
/// K为最大输入位数，保守O(K³)时间/O(K)位载荷，无共享可写状态或新unsafe。
pub fn prepare_rational_result<'l>(numerator:&IntegerRef<'_>,denominator:&IntegerRef<'_>,
    ledger:&'l ResourceLedger,cancel:CancellationToken<'_>)->Result<PreparedRational<'l>> {
    let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=rational_normalization_capacity(numerator,denominator); let capacities=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let (qnc,qdc,gc,sc)=capacities; let qnr=&qnc; let qdr=&qdc; let gr=&gc; let sr=&sc;
    let r=normalization_layouts(qnr,qdr,gr,sr); let layouts=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let (out_layout,scratch_layout)=layouts; let layout_ref=&out_layout; let count=layout_ref.capacity();
    let r=BudgetedBuffer::<u32,Building>::try_allocate(ledger,out_layout); let mut out=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let checked;
    {
        let owner_ref=&mut out; let mut loan=owner_ref.loan();
        let loan_ref=&mut loan; let r=loan_ref.fill_to(count,u32::MAX,cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let loan_ref=&mut loan; let packed=loan_ref.as_mut_slice();
        let r=split_rational_outputs(&mut *packed,qnr,qdr); let pair=match r {Ok(m)=>m,Err(e)=>return Err(e)}; let (qn,qd)=pair;
        let n_work=&mut *qn; let d_work=&mut *qd;
        let r=normalize_in_workspace(numerator,denominator,n_work,d_work,qnr,qdr,gr,sr,scratch_layout,ledger,cancel);
        let source=match r {Ok(m)=>m,Err(e)=>return Err(e)}; let source_ref=&source;
        checked=pack_and_check(source_ref,ledger,cancel);
        drop(source); drop(loan);
    }
    drop(out);
    let checked=match checked {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=checked.try_prepare(cancel); let prepared=match r {Ok(m)=>m,Err(pair)=>{let (e,returned)=pair; drop(returned); return Err(e);}};
    Ok(prepared)
}
