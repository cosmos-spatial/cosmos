//! 独立u128按第三A逐父重建H/Q与总价，不调用被验证的父聚合函数生成期望。
use super::{types::*,frames,support,query};
use cosmos_memory::{LoanBuffer,loan_control_costs};
fn s<Y>()->u128 {core::mem::size_of::<Y>() as u128}
fn ar<Y>()->u128 {s::<R<Y>>()+s::<Y>()+s::<Y>()+s::<E>()}
fn ao<Y>()->u128 {s::<Option<Y>>()+s::<Y>()+s::<Y>()+s::<E>()}
fn af<Y,Z>()->u128 {s::<FR<Y,Z>>()+2*s::<Y>()+s::<(E,Z)>()+s::<E>()+s::<Z>()}
fn independent_h()->[u128;14] {[
    4*s::<Cr>()+4*s::<U>()+8*ao::<D>()+2*ar::<X>()+s::<XX>()+s::<R<XX>>(),
    4*s::<M>()+2*s::<Cr>()+s::<L>()+4*s::<U>()+2*s::<B>()+ao::<MM>()+s::<MM>()+s::<R<MM>>()+s::<E>(),
    10*s::<M>()+2*s::<Cr>()+s::<L>()+6*s::<U>()+4*s::<B>()+3*ao::<MM>()+s::<M4>()+s::<R<M4>>()+s::<E>(),
    2*s::<Ir>()+14*s::<M>()+4*s::<Cr>()+s::<X>()+s::<Lr>()+s::<T>()+s::<Xr>()+s::<U>()+ar::<A>()+s::<Ar>()+s::<W>()+2*s::<Wr>()+2*ar::<()>()+ar::<M4>()+ar::<F>()+s::<R<F>>(),
    s::<Fr>()+s::<Ir>()+2*s::<Nr>()+2*s::<L>()+2*s::<U>()+3*ao::<D>()+ar::<X>()+s::<XUU>()+s::<R<XUU>>(),
    s::<L>()+2*s::<Wr>()+s::<Ur>()+s::<T>()+7*s::<U>()+4*s::<B>()+2*ar::<()>()+ar::<u32>()+s::<E>()+s::<R<B>>(),
    s::<L>()+2*s::<Wr>()+s::<Ur>()+s::<T>()+s::<U>()+ar::<B>()+s::<R<()>>(),
    s::<Fr>()+s::<Lr>()+s::<T>()+ar::<XUU>()+s::<X>()+3*s::<U>()+s::<Xr>()+ar::<A>()+s::<Ar>()+s::<W>()+2*s::<Wr>()+s::<Ir>()+2*s::<Nr>()+2*s::<L>()+3*ar::<()>()+af::<Z,A>()+af::<K,Z>()+s::<R<K>>(),
    s::<Fr>()+s::<Z>()+s::<T>()+ar::<()>()+ar::<XUU>()+s::<X>()+s::<Xr>()+6*s::<U>()+3*s::<B>()+2*s::<Zr>()+3*s::<L>()+ao::<LL>()+2*ar::<N>()+4*s::<Nr>()+s::<Ir>()+s::<G>()+2*ar::<O>()+s::<K>()+s::<E>()+s::<(E,Z)>()+s::<FR<K,Z>>(),
    s::<K>()+s::<T>()+ar::<()>()+s::<(E,K)>()+s::<Z>()+s::<G>()+2*s::<U>()+af::<P0,Z>()+s::<P>()+s::<K>()+s::<(E,K)>()+s::<FR<P,K>>(),
    2*s::<Ir>()+s::<Lr>()+s::<T>()+2*ar::<()>()+ar::<C4>()+4*s::<C>()+4*s::<Cr>()+ar::<XX>()+2*s::<X>()+s::<Xr>()+s::<U>()+ar::<A>()+s::<Ar>()+s::<W>()+2*s::<Wr>()+6*s::<M>()+ar::<MM>()+ar::<F>()+s::<Fr>()+ar::<K>()+af::<P,K>()+s::<R<P>>(),
    s::<P>()+s::<T>()+ar::<()>()+s::<(E,P)>()+s::<P0>()+s::<G>()+2*s::<U>()+af::<S,P0>()+s::<V>()+s::<P>()+s::<(E,P)>()+s::<FR<V,P>>(),
    s::<Vr>()+s::<T>()+ar::<()>()+2*s::<Sr>()+3*s::<L>()+5*s::<U>()+4*s::<B>()+ao::<LL>()+2*ar::<N>()+s::<G>()+ar::<I>()+s::<F>()+s::<E>()+s::<R<F>>(),
    s::<Vr>()+s::<Sr>()+ar::<S>()+s::<G>()+2*s::<U>()+s::<V>()+s::<R<V>>()
]}
fn max(v:&[u128])->u128 {*v.iter().max().unwrap()}
#[test]
fn all_fourteen_frames_queries_and_complete_sources_match_u128() {
    let h=independent_h();let actual=frames::held();for i in 0..14 {assert_eq!(actual[i].map(u128::from),Some(h[i]),"H{}",i+1);}
    let auxiliary=[s::<Zr>()+s::<&cosmos_memory::OwnedBuffer<u32,cosmos_memory::Frozen>>()+s::<L>(),
        s::<Zr>()+s::<&cosmos_memory::OwnedBuffer<u32,cosmos_memory::Frozen>>()+s::<U>(),s::<W>()+s::<()>(),s::<F>()+s::<()>(),s::<A>()+s::<()>(),s::<Z>()+s::<()>(),s::<K>()+s::<()>(),s::<P>()+s::<()>(),s::<V>()+s::<()>()];
    let actual_aux=support::auxiliaries();for i in 0..auxiliary.len(){assert_eq!(actual_aux[i].map(u128::from),Some(auxiliary[i]));}
    let query_h=4*ao::<D>()+5*ar::<D>()+s::<R<D>>();let combine_h=7*s::<D>()+s::<B>()+ao::<D>()+s::<R<D>>();
    assert_eq!(frames::query().map(u128::from),Some(query_h));assert_eq!(frames::combine().map(u128::from),Some(combine_h));
    let loan=const {loan_control_costs::<u32>()}.unwrap();let sources=const {query::source_terms()};let mut source_values=std::vec::Vec::new();for x in sources {source_values.push(u128::from(x.unwrap()));}
    let seven=[loan.len,loan.capacity,loan.slice,loan.append,loan.truncate,loan.mut_slice,loan.fill];for x in seven {source_values.push(u128::from(x));}
    let static_peak=max(&source_values);assert_eq!(const {query::static_support()}.map(u128::from),Some(static_peak));
    let m0=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap();let m2=u128::from(m0)+s::<LoanBuffer<'_,u32>>();let krt=u128::from(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());
    let rsh=u128::from(cosmos_runtime::shared_result_control_cost::<u32>().unwrap());let vrd=u128::from(cosmos_memory::shared_query_control_cost::<u32>().unwrap());
    let parent=h.iter().sum::<u128>()+auxiliary.iter().sum::<u128>()+query_h+combine_h;
    assert_eq!(const {query::all_held()}.map(u128::from),Some(parent));let total=parent+max(&[static_peak,m2,krt,rsh,vrd]);
    assert_eq!(u128::from(query::rational_owning_control_cost().unwrap()),total);
    let n=u128::from(crate::natural_representation_control_cost().unwrap());let j=u128::from(crate::integer_representation_control_cost().unwrap());let k=u128::from(crate::rational_normalization_control_cost().unwrap());
    let sm=s::<M>()+s::<U>()+s::<Option<MM>>();let sr=s::<L>()+s::<U>()+s::<Option<LL>>();
    let dw=auxiliary[2];let df=auxiliary[3];let da=auxiliary[4]+m2;let dz=auxiliary[5]+m2;let dk=auxiliary[6]+m2;
    let mut q=[0;14];q[0]=h[0]+n;q[1]=h[1]+max(&[n,sm]);q[2]=h[2]+max(&[n,sm]);q[3]=h[3]+max(&[n,k,krt,m2,u128::from(loan.fill),u128::from(loan.mut_slice),q[2],dw,da]);
    q[4]=h[4]+max(&[n,j,k]);q[5]=h[5]+max(&[n,u128::from(loan.append)]);q[6]=h[6]+q[5];
    q[8]=h[8]+max(&[n,j,k,q[4],sr,auxiliary[0]+vrd,auxiliary[1]+vrd]);q[7]=h[7]+max(&[n,j,k,q[4],q[6],q[8],m2,krt,dw,da,dz]);q[9]=h[9]+max(&[n,rsh]);
    q[10]=h[10]+max(&[n,k,q[0],q[1],q[3],q[7],q[9],m2,krt,u128::from(loan.fill),u128::from(loan.mut_slice),df,dw,da,dk]);q[11]=h[11]+max(&[n,rsh]);q[12]=h[12]+max(&[n,j,sr,vrd]);q[13]=h[13]+rsh;
    for (i,value) in q.iter().enumerate(){assert!(*value<=total,"Q{}超出C_O",i+1);}
    let qm=u128::from(cosmos_memory::two_buffer_query_control_cost().unwrap());let qr=u128::from(cosmos_runtime::shared_result_query_planning_control_cost(Some(qm as u64)).unwrap());let qv=u128::from(cosmos_memory::shared_query_planning_control_cost().unwrap());
    assert!(query_h+max(&[n,qm,krt,qr,qv,combine_h+n])<=total);
    std::println!("RBF08N production H={h:?}; Q={q:?}; aux={auxiliary:?}; query={query_h}; combine={combine_h}; Loan={seven:?}; M0={m0}; M2={m2}; Krt={krt}; Rsh={rsh}; Vrd={vrd}; C_O={total}");
}
#[test]
fn non_dominant_unknown_complete_loan_and_overflows_refuse() {
    let s=const {query::source_terms()};for i in 0..s.len(){let mut altered=s;altered[i]=None;assert_eq!(query::support_from(altered,const {loan_control_costs::<u32>()}),None);}
    assert_eq!(query::support_from(s,None),None);
    assert_eq!(crate::cost::arithmetic::frame(&[(0,None)],&[]),None);assert_eq!(crate::cost::arithmetic::frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(crate::cost::arithmetic::frame(&[(1,Some(u64::MAX)),(1,Some(1))],&[]),None);
    assert_eq!(query::combine(u64::MAX,1,0,0,0,0).unwrap_err().code,cosmos_foundation::ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(query::combine(1,u64::MAX,0,0,0,0).unwrap_err().code,cosmos_foundation::ErrorCode::RepresentationCapacityExceeded);
}
