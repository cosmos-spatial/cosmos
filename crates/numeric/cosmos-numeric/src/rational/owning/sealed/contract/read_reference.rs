//! B2读取逐父与TG-N1新增Error的独立u128参考。
use super::{s,ar,ao,max,query_h,scalar,base_sources};
use super::super::{cost_types::*,read_cost,cost};
#[test]
fn read_all_parents_complete_query_and_tg_n1_error_u128() {
    let b=s::<Vr>()+2*s::<L>()+s::<B>()+2*s::<Sr>()+2*s::<D>()+5*s::<U>()+11*ao::<D>()+s::<D>()+s::<R<D>>();
    let plan=2*s::<D>()+ar::<D>()+2*ao::<D>()+s::<HP>()+s::<R<HP>>();
    let verify=s::<Vr>()+s::<Ir>()+s::<Nr>()+s::<T>()+ar::<F>()+s::<Fr>()+s::<Ir>()+s::<Nr>()+2*ar::<O>()+s::<E>()+s::<R<()>>();
    let shared=s::<Vr>()+s::<Ir>()+s::<Nr>()+s::<T>()+ar::<V>()+s::<Vr>()+2*ar::<()>()+s::<R<()>>();
    let consumed=s::<V>()+s::<Ir>()+s::<Nr>()+s::<T>()+s::<Vr>()+ar::<V>()+s::<Vr>()+ar::<()>()+s::<R<()>>();
    let common=2*s::<L>()+s::<G>()+s::<Cs>()+s::<D>()+s::<T>()+ar::<()>()+2*ar::<N>()+ar::<I>()+s::<Ir>()+s::<Nr>()+ar::<D>()+ar::<HP>()+4*s::<D>()+ar::<Lg>()+s::<Lr>()+s::<R<()>>()+ar::<RO>()+s::<R<RO>>();
    let outer=s::<Vr>()+common;let h=[b,plan,verify,shared,consumed,shared+s::<Cs>()+s::<E>(),scalar::<()>(),outer,s::<V>()+s::<Vr>()+common,outer,outer,query_h()];
    for (i,actual) in read_cost::held().iter().enumerate(){assert_eq!(actual.map(u128::from),Some(h[i]),"read H[{i}]");}
    let c=base_sources();assert_eq!(cost::common_sources().map(|v|u128::from(v.unwrap())),c);let own=u128::from(crate::rational_owning_control_cost().unwrap());let total=h.iter().sum::<u128>()+max(&[max(&c),own]);assert_eq!(u128::from(cost::read_control_cost().unwrap()),total);
    let krt=u128::from(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());let rsh=u128::from(cosmos_runtime::shared_result_control_cost::<u32>().unwrap());let drop_v=s::<V>()+s::<()>()+rsh;
    let mut q=[0;12];q[0]=h[0]+max(&[c[0],own]);q[2]=h[2]+max(&[own,c[1],c[0],c[2]]);q[3]=h[3]+max(&[own,q[2],drop_v]);q[4]=h[4]+max(&[own,q[2],drop_v]);q[5]=h[5]+max(&[own,c[4],q[2],drop_v,c[0]]);q[6]=h[6]+max(&[krt,c[0]]);q[11]=h[11]+max(&[own,c[0]]);q[1]=h[1]+max(&[q[11],c[0]]);
    q[7]=h[7]+max(&[c[3],c[0],c[1],own,q[0],q[1],q[3],q[6]]);q[8]=h[8]+max(&[c[3],c[0],c[1],own,q[0],q[1],q[4],q[6],drop_v]);q[9]=h[9]+max(&[c[3],c[0],c[1],own,q[0],q[1],q[5],q[6]]);q[10]=h[10]+max(&[q[7]-h[7],c[4]]);
    for (i,value) in q.iter().enumerate(){assert!(*value<=total,"read Q[{i}]");}std::println!("RBF08N read H={h:?}; Q={q:?}; sources={c:?}; E={total}");
}
