//! B1全部实例父H，含查询、三恢复实例及五阶段外层；每槽按完整类型。
use crate::cost::arithmetic::{frame,size};
use super::{cost_types::*,cost::{ar,ao,af,host_query_held,sum}};
const fn recovered<Y,Z>()->Option<u64> {frame(&[(1,size::<FR<Y,Z>>()),(1,size::<Lr>()),(2,size::<J>()),(1,size::<Y>()),(1,size::<(E,Z)>()),(1,size::<E>()),(1,size::<Z>()),(1,size::<R<()>>()),(1,size::<GT>())],&[])}
pub(super) const fn held()->[Option<u64>;31] {
    let borrowed=frame(&[(2,size::<L>()),(4,size::<U>()),(7,ao::<D>()),(1,size::<R<D>>())],&[]);
    let plan=frame(&[(2,size::<Ir>()),(2,size::<D>()),(1,ar::<C4>()),(4,size::<C>()),(4,size::<Cr>()),(1,ar::<XX>()),(2,size::<X>()),(2,size::<Xr>()),(2,size::<D>()),
        (1,ar::<Xc>()),(1,size::<Xcr>()),(1,size::<D>()),(3,ao::<D>()),(1,size::<D>()),(2,size::<B>()),(1,ar::<D>()),(3,ao::<D>()),(1,size::<HP>()),(1,size::<R<HP>>())],&[]);
    let publish=frame(&[(2,size::<L>()),(2,size::<G>()),(1,size::<Cs>()),(1,size::<D>()),(1,size::<T>()),(1,ar::<()>()),(2,ar::<N>()),(2,ar::<I>()),(2,size::<Ir>()),
        (1,ar::<D>()),(1,ar::<HP>()),(4,size::<D>()),(1,ar::<Lg>()),(1,size::<Lr>()),(1,size::<R<P>>()),(1,ar::<PO>()),(1,size::<R<PO>>())],&[]);
    let finish=frame(&[(1,size::<R<P>>()),(1,size::<P>()),(1,size::<E>()),(1,size::<Lr>()),(1,size::<T>()),
        (1,af::<V,P>()),(1,size::<R<V>>()),(1,size::<&R<V>>()),(1,ar::<()>()),(1,size::<J>()),(1,size::<PO>()),(1,size::<R<PO>>())],&[]);
    let drop_i=frame(&[(1,size::<I>()),(1,size::<()>())],&[]);
    let stage_b=frame(&[(1,size::<Fr>()),(1,size::<Ir>()),(2,size::<Nr>()),(2,size::<L>()),(5,size::<U>()),(9,ao::<D>()),(1,size::<R<D>>())],&[]);
    let stage_plan=frame(&[(1,size::<Fr>()),(1,size::<B>()),(1,size::<D>()),(1,ar::<D>()),(1,ar::<XUU>()),(1,size::<X>()),(2,size::<U>()),(1,size::<Xr>()),(1,size::<D>()),
        (1,ar::<Xc>()),(1,size::<Xcr>()),(1,size::<D>()),(1,ao::<D>()),(1,size::<D>()),(1,ar::<D>()),(3,ao::<D>()),(1,size::<HP>()),(1,size::<R<HP>>())],&[]);
    let failed=frame(&[(1,size::<E>()),(1,size::<Lr>()),(2,size::<J>()),(1,size::<R<()>>()),(1,size::<GT>())],&[]);
    let plain=frame(&[(1,size::<R<K>>()),(1,size::<Lr>()),(2,size::<J>()),(1,size::<K>()),(1,size::<E>()),(1,size::<R<()>>()),(1,size::<GT>())],&[]);
    let finish_gate=frame(&[(1,size::<GT>()),(1,size::<Lr>()),(1,size::<R<()>>()),(2,size::<J>()),(1,ar::<()>()),(1,size::<J>()),(1,size::<SO>()),(1,size::<R<SO>>())],&[]);
    let pack=frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<T>()),(1,size::<R<K>>()),(2,size::<GT>())],&[]);
    let control=frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<T>()),(1,ar::<K>()),(1,size::<FR<P,K>>()),(2,size::<GT>())],&[]);
    let control_cancel=frame(&[(1,control),(1,size::<Cs>())],&[]);
    let check_cancel=frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<Cs>()),(1,size::<T>()),(1,ar::<K>()),(1,size::<Z>()),(1,size::<G>()),(2,size::<U>()),(1,size::<FR<K,Z>>()),(2,size::<GT>())],&[]);
    let outer=frame(&[(1,size::<Fr>()),(1,size::<Cs>()),(1,size::<T>()),(1,ar::<()>()),(1,ar::<HP>()),(4,size::<D>()),(1,ar::<Lg>()),(1,size::<Lr>()),(1,size::<GT>()),(1,ar::<SO>()),(1,size::<R<SO>>())],&[]);
    let prefix=frame(&[(2,size::<L>()),(5,size::<U>()),(5,size::<B>()),(2,ar::<u32>()),(1,size::<E>()),(1,size::<R<()>>())],&[]);
    let copy=frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<Cs>()),(1,size::<T>()),(1,ar::<XUU>()),(1,size::<X>()),(2,size::<U>()),(1,size::<Ir>()),(1,size::<Nr>()),(1,size::<L>()),(1,size::<B>()),
        (1,ar::<A>()),(1,size::<Ar>()),(1,size::<W>()),(1,size::<U>()),(2,size::<Wr>()),(2,size::<Ur>()),(1,ar::<B>()),(1,ar::<()>()),(2,size::<Wsr>()),(2,size::<L>()),(2,size::<U>()),
        (1,size::<R<B>>()),(1,size::<R<()>>()),(1,size::<CE>()),(1,size::<Option<CE>>()),(2,size::<J>()),(2,size::<CW>()),(1,size::<E>())],&[]);
    let copy_failed=frame(&[(1,size::<E>()),(1,size::<Lr>()),(2,size::<J>()),(1,size::<R<B>>()),(1,size::<Option<CE>>()),(2,size::<CW>())],&[]);
    let copy_finish=frame(&[(1,size::<CW>()),(1,size::<Lr>()),(1,size::<R<B>>()),(1,size::<Option<CE>>()),(2,size::<J>()),(1,ar::<()>()),(1,size::<J>()),(1,size::<CO>()),(1,size::<R<CO>>())],&[]);
    let copy_outer=frame(&[(1,size::<Fr>()),(1,size::<Cs>()),(1,size::<T>()),(1,ar::<()>()),(1,ar::<HP>()),(4,size::<D>()),(1,ar::<Lg>()),(1,size::<Lr>()),(1,size::<CW>()),(1,ar::<CO>()),(1,size::<R<CO>>())],&[]);
    let building=frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<T>()),(1,ar::<XUU>()),(1,size::<X>()),(3,size::<U>()),(1,size::<Xr>()),(1,ar::<A>()),(1,size::<Ar>()),(1,size::<W>()),(2,size::<Wr>()),
        (1,size::<Ir>()),(2,size::<Nr>()),(2,size::<L>()),(3,ar::<()>()),(1,size::<AU>()),(1,size::<R<AU>>())],&[]);
    let freeze=frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<T>()),(1,ar::<AU>()),(1,size::<A>()),(2,size::<U>()),(1,size::<FR<Z,A>>()),(2,size::<GT>())],&[]);
    [borrowed,plan,publish,publish,finish,drop_i,stage_b,stage_plan,failed,plain,recovered::<P,K>(),recovered::<K,Z>(),recovered::<Z,A>(),finish_gate,
        pack,control,control_cancel,check_cancel,outer,outer,outer,outer,outer,prefix,copy,copy_failed,copy_finish,copy_outer,building,freeze,host_query_held()]
}
pub(super) const fn all_held()->Option<u64> {sum(&held())}
