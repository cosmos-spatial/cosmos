//! 全部旧来源、完整Loan七字段及查询自身严格组合；不建立运行期费用数组。
use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_memory::{LoanBuffer,LoanControlCosts,loan_control_costs,two_buffer_query_control_cost,shared_query_control_cost,
    shared_query_planning_control_cost};
use cosmos_runtime::{two_buffer_control_cost,resource_entry_control_cost,shared_result_control_cost,shared_result_query_planning_control_cost};
use crate::{natural_representation_control_cost,integer_representation_control_cost,rational_normalization_control_cost,
    cost::arithmetic::{frame,size}};
use super::{frames,support};
pub(super) const fn support_from(s:[Option<u64>;8],loan:Option<LoanControlCosts>)->Option<u64> {
    let loan=match loan {Some(loan)=>loan,None=>return None};
    frame(&[],&[s[0],s[1],s[2],Some(loan.len),Some(loan.capacity),Some(loan.slice),Some(loan.append),Some(loan.truncate),Some(loan.mut_slice),Some(loan.fill),s[3],s[4],s[5],s[6],s[7]])
}
pub(super) const fn source_terms()->[Option<u64>;8] {
    let qm=two_buffer_query_control_cost();
    [natural_representation_control_cost(),integer_representation_control_cost(),rational_normalization_control_cost(),support::split_mut(),support::split_ro(),qm,shared_result_query_planning_control_cost(qm),shared_query_planning_control_cost()]
}
pub(super) const fn static_support()->Option<u64> {support_from(source_terms(),loan_control_costs::<u32>())}
pub(super) const fn all_held()->Option<u64> {
    let h=frames::held(); let a=support::auxiliaries();
    frame(&[(1,h[0]),(1,h[1]),(1,h[2]),(1,h[3]),(1,h[4]),(1,h[5]),(1,h[6]),(1,h[7]),(1,h[8]),(1,h[9]),(1,h[10]),(1,h[11]),(1,h[12]),(1,h[13]),
        (1,a[0]),(1,a[1]),(1,a[2]),(1,a[3]),(1,a[4]),(1,a[5]),(1,a[6]),(1,a[7]),(1,a[8]),(1,frames::query()),(1,frames::combine())],&[])
}
/// 六标量来源均已实际成功；一个peak/复用判断后受检求和，无动态存储。
/// O(1)时间/空间，来源缺失在调用前拒绝；溢出为表示容量错误。
pub(super) fn combine(parent:u64,support:u64,m2:u64,krt:u64,rsh:u64,vrd:u64)->Result<u64> {
    let mut peak=support;
    let mut larger=m2>peak; if larger {peak=m2;}
    larger=krt>peak; if larger {peak=krt;}
    larger=rsh>peak; if larger {peak=rsh;}
    larger=vrd>peak; if larger {peak=vrd;}
    let r=checked_add(parent,peak); let result=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    Ok(result)
}
/// 完整十四生产父、Frozen包装/释放及本查询的保守源码对象费用。
/// 所有const来源及运行期M0/Krt/Rsh/Vrd严格成功；两个长活Loan以M2补足。
/// O(1)时间/空间，无申请，不代动态载荷、完整宿主E或实际机器栈。
pub fn rational_owning_control_cost()->Result<u64> {
    let r=const {all_held()}; let parent=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=const {static_support()}; let support=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=const {size::<LoanBuffer<'_,u32>>()}; let loan=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=two_buffer_control_cost::<u32>(); let m0=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=checked_add(m0,loan); let m2=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=resource_entry_control_cost::<u32>(); let krt=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=shared_result_control_cost::<u32>(); let rsh=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=shared_query_control_cost::<u32>(); let vrd=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=combine(parent,support,m2,krt,rsh,vrd); let result=match r {Ok(m)=>m,Err(e)=>return Err(e)}; Ok(result)
}
