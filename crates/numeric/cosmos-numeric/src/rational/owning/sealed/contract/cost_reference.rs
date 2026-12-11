//! B1逐父独立u128数学参考；不复用被验证frame/父聚合生成expected。
use super::{cost_types::*,creation_cost,cost};
#[path="read_reference.rs"] mod read_reference;
#[path="integration_reference.rs"] mod integration_reference;
pub(super) fn s<Y>()->u128 {core::mem::size_of::<Y>() as u128}
pub(super) fn ar<Y>()->u128 {s::<R<Y>>()+2*s::<Y>()+s::<E>()}
pub(super) fn ao<Y>()->u128 {s::<Option<Y>>()+2*s::<Y>()+s::<E>()}
pub(super) fn af<Y,Z>()->u128 {s::<FR<Y,Z>>()+2*s::<Y>()+s::<(E,Z)>()+s::<E>()+s::<Z>()}
pub(super) fn max(xs:&[u128])->u128 {*xs.iter().max().unwrap()}
pub(super) fn query_h()->u128 {2*ao::<D>()+ar::<D>()+s::<D>()+s::<B>()+ao::<D>()+s::<R<D>>()}
pub(super) fn scalar<Y>()->u128 {s::<R<Y>>()+s::<Lr>()+s::<T>()+ar::<()>()+s::<Y>()+s::<E>()+ar::<()>()+s::<R<Y>>()+s::<J>()+s::<(R<Y>,J)>()+s::<R<(R<Y>,J)>>()}
fn recovered<Y,Z>()->u128 {s::<FR<Y,Z>>()+s::<Lr>()+2*s::<J>()+s::<Y>()+s::<(E,Z)>()+s::<E>()+s::<Z>()+s::<R<()>>()+s::<GT>()}
fn creation_h()->[u128;31] {
    let b=2*s::<L>()+4*s::<U>()+7*ao::<D>()+s::<R<D>>();
    let plan=2*s::<Ir>()+2*s::<D>()+ar::<C4>()+4*s::<C>()+4*s::<Cr>()+ar::<XX>()+2*s::<X>()+2*s::<Xr>()+2*s::<D>()+ar::<Xc>()+s::<Xcr>()+s::<D>()+3*ao::<D>()+s::<D>()+2*s::<B>()+ar::<D>()+3*ao::<D>()+s::<HP>()+s::<R<HP>>();
    let publish=2*s::<L>()+2*s::<G>()+s::<Cs>()+s::<D>()+s::<T>()+ar::<()>()+2*ar::<N>()+2*ar::<I>()+2*s::<Ir>()+ar::<D>()+ar::<HP>()+4*s::<D>()+ar::<Lg>()+s::<Lr>()+s::<R<P>>()+ar::<PO>()+s::<R<PO>>();
    let finish=s::<R<P>>()+s::<P>()+s::<E>()+s::<Lr>()+s::<T>()+af::<V,P>()+s::<R<V>>()+s::<&R<V>>()+ar::<()>()+s::<J>()+s::<PO>()+s::<R<PO>>();
    let stage_b=s::<Fr>()+s::<Ir>()+2*s::<Nr>()+2*s::<L>()+5*s::<U>()+9*ao::<D>()+s::<R<D>>();
    let stage_plan=s::<Fr>()+s::<B>()+s::<D>()+ar::<D>()+ar::<XUU>()+s::<X>()+2*s::<U>()+s::<Xr>()+s::<D>()+ar::<Xc>()+s::<Xcr>()+s::<D>()+ao::<D>()+s::<D>()+ar::<D>()+3*ao::<D>()+s::<HP>()+s::<R<HP>>();
    let failed=s::<E>()+s::<Lr>()+2*s::<J>()+s::<R<()>>()+s::<GT>();
    let plain=s::<R<K>>()+s::<Lr>()+2*s::<J>()+s::<K>()+s::<E>()+s::<R<()>>()+s::<GT>();
    let gate=s::<GT>()+s::<Lr>()+s::<R<()>>()+2*s::<J>()+ar::<()>()+s::<J>()+s::<SO>()+s::<R<SO>>();
    let pack=s::<Fr>()+s::<Lr>()+s::<T>()+s::<R<K>>()+2*s::<GT>();
    let control=s::<Fr>()+s::<Lr>()+s::<T>()+ar::<K>()+s::<FR<P,K>>()+2*s::<GT>();
    let check=s::<Fr>()+s::<Lr>()+s::<Cs>()+s::<T>()+ar::<K>()+s::<Z>()+s::<G>()+2*s::<U>()+s::<FR<K,Z>>()+2*s::<GT>();
    let outer=s::<Fr>()+s::<Cs>()+s::<T>()+ar::<()>()+ar::<HP>()+4*s::<D>()+ar::<Lg>()+s::<Lr>()+s::<GT>()+ar::<SO>()+s::<R<SO>>();
    let prefix=2*s::<L>()+5*s::<U>()+5*s::<B>()+2*ar::<u32>()+s::<E>()+s::<R<()>>();
    let copy=s::<Fr>()+s::<Lr>()+s::<Cs>()+s::<T>()+ar::<XUU>()+s::<X>()+2*s::<U>()+s::<Ir>()+s::<Nr>()+s::<L>()+s::<B>()+ar::<A>()+s::<Ar>()+s::<W>()+s::<U>()+2*s::<Wr>()+2*s::<Ur>()+ar::<B>()+ar::<()>()+2*s::<Wsr>()+2*s::<L>()+2*s::<U>()+s::<R<B>>()+s::<R<()>>()+s::<CE>()+s::<Option<CE>>()+2*s::<J>()+2*s::<CW>()+s::<E>();
    let copy_failed=s::<E>()+s::<Lr>()+2*s::<J>()+s::<R<B>>()+s::<Option<CE>>()+2*s::<CW>();
    let copy_finish=s::<CW>()+s::<Lr>()+s::<R<B>>()+s::<Option<CE>>()+2*s::<J>()+ar::<()>()+s::<J>()+s::<CO>()+s::<R<CO>>();
    let copy_outer=s::<Fr>()+s::<Cs>()+s::<T>()+ar::<()>()+ar::<HP>()+4*s::<D>()+ar::<Lg>()+s::<Lr>()+s::<CW>()+ar::<CO>()+s::<R<CO>>();
    let building=s::<Fr>()+s::<Lr>()+s::<T>()+ar::<XUU>()+s::<X>()+3*s::<U>()+s::<Xr>()+ar::<A>()+s::<Ar>()+s::<W>()+2*s::<Wr>()+s::<Ir>()+2*s::<Nr>()+2*s::<L>()+3*ar::<()>()+s::<AU>()+s::<R<AU>>();
    let freeze=s::<Fr>()+s::<Lr>()+s::<T>()+ar::<AU>()+s::<A>()+2*s::<U>()+s::<FR<Z,A>>()+2*s::<GT>();
    [b,plan,publish,publish,finish,s::<I>()+s::<()>(),stage_b,stage_plan,failed,plain,recovered::<P,K>(),recovered::<K,Z>(),recovered::<Z,A>(),gate,pack,control,control+s::<Cs>(),check,
        outer,outer,outer,outer,outer,prefix,copy,copy_failed,copy_finish,copy_outer,building,freeze,query_h()]
}
pub(super) fn base_sources()->[u128;5] {
    let token=s::<Cs>()+s::<Option<Cs>>()+s::<T>();
    use core::sync::atomic::{AtomicBool,Ordering};
    let get=2*s::<*mut u8>();let cast=2*s::<*mut u8>();let intr=s::<*mut u8>()+s::<u8>()+s::<()>();
    let atomic=s::<*mut u8>()+s::<u8>()+s::<Ordering>()+s::<()>()+intr;
    let store=s::<&AtomicBool>()+s::<B>()+s::<Ordering>()+3*s::<*mut u8>()+s::<u8>()+s::<()>()+max(&[get,cast,atomic]);
    let request=s::<Cs>()+s::<&AtomicBool>()+s::<B>()+s::<Ordering>()+s::<()>()+store;
    assert_eq!(cost::request_chain().map(|v|u128::from(v.unwrap())),[get,cast,intr,atomic,store,request]);
    [u128::from(crate::natural_representation_control_cost().unwrap()),u128::from(crate::integer_representation_control_cost().unwrap()),u128::from(crate::rational_normalization_control_cost().unwrap()),token,request]
}
#[test]
fn creation_all_instantiated_parents_complete_source_and_query_u128() {
    let h=creation_h();let actual=creation_cost::held();for i in 0..h.len(){assert_eq!(actual[i].map(u128::from),Some(h[i]),"B1 H[{i}]");}
    let c=base_sources();let cl=u128::from(cosmos_memory::shared_control_layout_control_cost::<u32>().unwrap());let al=u128::from(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u32>().unwrap());
    let sources=[c[0],c[1],c[2],cl,al,c[3],c[4]];assert_eq!(cost::creation_sources().map(|v|u128::from(v.unwrap())),sources);
    let parent=h.iter().sum::<u128>();assert_eq!(creation_cost::all_held().map(u128::from),Some(parent));let own=u128::from(crate::rational_owning_control_cost().unwrap());let total=parent+max(&[max(&sources),own]);assert_eq!(u128::from(cost::creation_control_cost().unwrap()),total);
    // 每条固定Q按合同的调用关系独立组合；平坦父总和须同时支配业务及查询。
    let krt=u128::from(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());let rsh=u128::from(cosmos_runtime::shared_result_control_cost::<u32>().unwrap());let m2=u128::from(cosmos_runtime::two_buffer_control_cost::<u32>().unwrap())+s::<W>();
    let drop_k=s::<K>()+s::<()>()+m2;let drop_p=s::<P>()+s::<()>()+rsh;let drop_z=s::<Z>()+s::<()>()+m2;let drop_a=s::<A>()+s::<()>()+m2;
    let mut q=[0;31];q[0]=h[0]+c[0];q[5]=h[5];q[4]=h[4]+max(&[own,krt,drop_p]);q[30]=h[30]+max(&[own,c[0]]);q[1]=h[1]+max(&[own,c[2],cl,q[30]]);q[2]=h[2]+max(&[c[3],c[0],c[1],own,q[0],q[1],q[4],q[5]]);q[3]=h[3]+max(&[q[2]-h[2],c[4]]);
    q[6]=h[6]+max(&[c[0],c[1],c[2]]);q[7]=h[7]+max(&[q[6],own,cl,q[30]]);q[8]=h[8]+krt;q[9]=h[9]+max(&[krt,drop_k]);q[10]=h[10]+max(&[krt,drop_p,drop_k]);q[11]=h[11]+max(&[krt,drop_k,drop_z]);q[12]=h[12]+max(&[krt,drop_z,drop_a]);q[13]=h[13]+krt;
    q[14]=h[14]+max(&[own,q[9]]);q[15]=h[15]+max(&[own,q[10],q[8]]);q[16]=h[16]+max(&[own,c[4],q[10],q[8]]);q[17]=h[17]+max(&[own,c[4],q[11],q[8]]);
    q[23]=h[23]+c[0];q[25]=h[25]+krt;q[24]=h[24]+max(&[own,c[4],q[23],q[25]]);q[26]=h[26]+krt;q[27]=h[27]+max(&[c[3],c[0],q[7],krt,q[24],q[26]]);q[28]=h[28]+own;q[29]=h[29]+max(&[q[28],own,q[12],q[8]]);
    let works=[q[14],q[15],q[16],q[17],q[29]];for i in 0..5{q[18+i]=h[18+i]+max(&[c[3],c[0],q[7],krt,works[i],q[13]]);}
    for (i,value) in q.iter().enumerate(){assert!(*value<=total,"B1 Q[{i}]");}std::println!("RBF08N creation H={h:?}; Q={q:?}; sources={sources:?}; E={total}");
}
#[test]
fn all_host_sources_unknown_and_checked_combinations_refuse() {
    let sets=[cost::creation_sources().to_vec(),cost::common_sources().to_vec(),cost::integration_sources().to_vec()];
    for set in sets {for i in 0..set.len(){let mut altered=set.clone();altered[i]=None;assert_eq!(crate::cost::arithmetic::frame(&[],&altered),None);}}
    assert_eq!(cost::sum(&[Some(u64::MAX),Some(1)]),None);assert_eq!(cost::sum(&[Some(0),None]),None);
    assert_eq!(crate::cost::arithmetic::frame(&[(0,None)],&[]),None);assert_eq!(crate::cost::arithmetic::frame(&[(u64::MAX,Some(2))],&[]),None);
    assert_eq!(crate::cost::arithmetic::frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
}
