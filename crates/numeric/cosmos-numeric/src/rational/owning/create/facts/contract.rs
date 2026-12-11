//! G03：真实已取得B/D与尚未执行的E/R/L分别投影。
use cosmos_foundation::CancellationToken;
use cosmos_diagnostics::{Resource,NumberFact};
use super::super::{input::bind_i128, resources::{creation_borrowed_bytes,creation_dynamic_bound}, contract::{created,planning_facts}};
#[test]
fn partial_plan_maps_only_obtained_fields() {
    let mut n=[0;4];let mut d=[0;4];let numerator=bind_i128(6,&mut n,CancellationToken::empty()).unwrap();
    let denominator=bind_i128(15,&mut d,CancellationToken::empty()).unwrap();let mut planning=planning_facts();
    let b=created(creation_borrowed_bytes(None));let peak=created(creation_dynamic_bound(&numerator,&denominator));
    planning.borrowed=Some(b);planning.dynamic_peak=Some(peak);
    match super::creation_plan_record(&planning) {Resource::WorkingSetPlan {borrowed,control,dynamic_peak,reserved,limit}=>{
        assert_eq!(borrowed,NumberFact::Known(b));assert_eq!(dynamic_peak,NumberFact::Known(peak));
        assert_eq!(control,NumberFact::Unavailable);assert_eq!(reserved,NumberFact::Unavailable);assert_eq!(limit,NumberFact::Unavailable);
    },_=>panic!("部分计划分类错误")}
}
