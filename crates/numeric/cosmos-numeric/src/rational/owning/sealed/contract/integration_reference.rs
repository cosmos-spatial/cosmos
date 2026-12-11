//! 最小算术集成逐父独立u128参考，含三区保守多槽与查询。
use super::{s,ar,ao,max,query_h,scalar,base_sources};
use super::super::{cost_types::*,integration_cost,cost};
#[test]
fn integration_all_parents_real_sources_and_query_u128() {
    let h=[s::<Vr>()+2*s::<Sr>()+2*s::<D>()+2*s::<U>()+5*ao::<D>()+s::<R<D>>(),
        2*s::<Cr>()+2*s::<U>()+3*ao::<D>()+ar::<X>()+s::<R<X>>(),
        3*s::<Cr>()+3*s::<U>()+5*ao::<D>()+ar::<X>()+s::<R<X>>(),
        7*s::<M>()+3*s::<Cr>()+s::<L>()+6*s::<U>()+3*s::<B>()+2*ao::<MM>()+s::<M3>()+s::<R<M3>>()+s::<E>(),
        3*s::<Fr>()+2*s::<Cr>()+s::<X>()+s::<Lr>()+s::<T>()+s::<Xr>()+s::<U>()+ar::<A>()+s::<Ar>()+s::<W>()+2*s::<Wr>()+2*ar::<()>()+6*s::<M>()+ar::<MM>()+ar::<O>()+s::<R<O>>(),
        s::<Fr>()+3*s::<Cr>()+s::<X>()+s::<Lr>()+s::<T>()+s::<Xr>()+s::<U>()+ar::<A>()+s::<Ar>()+s::<W>()+2*s::<Wr>()+2*ar::<()>()+8*s::<M>()+ar::<M3>()+ar::<SC>()+s::<R<SC>>(),
        s::<Fr>()+5*s::<Cr>()+2*s::<X>()+s::<Lr>()+s::<T>()+ar::<O>()+ar::<SC>()+s::<IT>()+s::<R<IT>>(),
        s::<Vr>()+s::<Cs>()+s::<D>()+s::<T>()+ar::<()>()+ar::<F>()+s::<Fr>()+ar::<C2>()+2*s::<C>()+2*s::<Cr>()+ar::<C3>()+3*s::<C>()+3*s::<Cr>()+2*ar::<X>()+2*s::<Xr>()+2*s::<D>()+s::<D>()+s::<B>()+2*ar::<D>()+3*ao::<D>()+ar::<Lg>()+s::<Lr>()+s::<R<IT>>()+ar::<IO>()+s::<R<IO>>(),scalar::<IT>(),query_h()];
    for (i,actual) in integration_cost::held().iter().enumerate(){assert_eq!(actual.map(u128::from),Some(h[i]),"integration H[{i}]");}
    let c=base_sources();let l=u128::from(crate::rational_comparison_control_cost().unwrap());let m=u128::from(crate::rational_square_control_cost().unwrap());let al=u128::from(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u32>().unwrap());let sources=[c[0],c[1],c[2],l,m,al,c[3]];
    assert_eq!(cost::integration_sources().map(|v|u128::from(v.unwrap())),sources);let own=u128::from(crate::rational_owning_control_cost().unwrap());let total=h.iter().sum::<u128>()+max(&[max(&sources),own]);assert_eq!(u128::from(cost::integration_control_cost().unwrap()),total);
    let krt=u128::from(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());let mut q=[0;10];q[0]=h[0]+max(&[c[0],own]);q[1]=h[1]+c[0];q[2]=h[2]+c[0];q[3]=h[3]+own;q[4]=h[4]+max(&[own,l]);q[5]=h[5]+max(&[own,m,q[3]]);q[6]=h[6]+max(&[q[4],q[5]]);q[8]=h[8]+max(&[krt,c[0]]);q[9]=h[9]+max(&[own,c[0]]);q[7]=h[7]+max(&[c[3],own,l,m,al,q[0],q[1],q[2],q[9],q[6],q[8],s::<F>()+s::<()>()]);
    for (i,value) in q.iter().enumerate(){assert!(*value<=total,"integration Q[{i}]");}std::println!("RBF08N integration H={h:?}; Q={q:?}; sources={sources:?}; E={total}");
}
