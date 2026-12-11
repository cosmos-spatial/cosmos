//! B2读取全部父、四外层与查询；R6本父Error及C_N保留。
use crate::cost::arithmetic::{frame,size};
use super::{cost_types::*,cost::{ar,ao,sum,host_query_held}};
pub(super) const fn scalar_finish<Y>()->Option<u64> {frame(&[(1,size::<R<Y>>()),(1,size::<Lr>()),(1,size::<T>()),(1,ar::<()>()),(1,size::<Y>()),(1,size::<E>()),
    (1,ar::<()>()),(1,size::<R<Y>>()),(1,size::<J>()),(1,size::<(R<Y>,J)>()),(1,size::<R<(R<Y>,J)>>())],&[])}
pub(super) const fn held()->[Option<u64>;12] {
    let borrowed=frame(&[(1,size::<Vr>()),(2,size::<L>()),(1,size::<B>()),(2,size::<Sr>()),(2,size::<D>()),(5,size::<U>()),(11,ao::<D>()),(1,size::<D>()),(1,size::<R<D>>())],&[]);
    let plan=frame(&[(2,size::<D>()),(1,ar::<D>()),(2,ao::<D>()),(1,size::<HP>()),(1,size::<R<HP>>())],&[]);
    let verify=frame(&[(1,size::<Vr>()),(1,size::<Ir>()),(1,size::<Nr>()),(1,size::<T>()),(1,ar::<F>()),(1,size::<Fr>()),(1,size::<Ir>()),(1,size::<Nr>()),(2,ar::<O>()),(1,size::<E>()),(1,size::<R<()>>())],&[]);
    let shared=frame(&[(1,size::<Vr>()),(1,size::<Ir>()),(1,size::<Nr>()),(1,size::<T>()),(1,ar::<V>()),(1,size::<Vr>()),(2,ar::<()>()),(1,size::<R<()>>())],&[]);
    let consumed=frame(&[(1,size::<V>()),(1,size::<Ir>()),(1,size::<Nr>()),(1,size::<T>()),(1,size::<Vr>()),(1,ar::<V>()),(1,size::<Vr>()),(1,ar::<()>()),(1,size::<R<()>>())],&[]);
    let cancelled=frame(&[(1,shared),(1,size::<Cs>()),(1,size::<E>())],&[]);
    let common=frame(&[(2,size::<L>()),(1,size::<G>()),(1,size::<Cs>()),(1,size::<D>()),(1,size::<T>()),(1,ar::<()>()),(2,ar::<N>()),(1,ar::<I>()),(1,size::<Ir>()),(1,size::<Nr>()),
        (1,ar::<D>()),(1,ar::<HP>()),(4,size::<D>()),(1,ar::<Lg>()),(1,size::<Lr>()),(1,size::<R<()>>()),(1,ar::<RO>()),(1,size::<R<RO>>())],&[]);
    let outer=frame(&[(1,size::<Vr>()),(1,common)],&[]);let consume=frame(&[(1,size::<V>()),(1,size::<Vr>()),(1,common)],&[]);
    [borrowed,plan,verify,shared,consumed,cancelled,scalar_finish::<()>(),outer,consume,outer,outer,host_query_held()]
}
pub(super) const fn all_held()->Option<u64> {sum(&held())}
