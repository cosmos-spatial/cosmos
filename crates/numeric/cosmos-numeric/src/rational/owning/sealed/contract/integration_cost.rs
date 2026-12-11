//! B2最小算术集成八父、标量finish及完整查询；三区多槽为已审保守覆盖。
use crate::cost::arithmetic::{frame,size};
use super::{cost_types::*,cost::{ar,ao,sum,host_query_held},read_cost::scalar_finish};
pub(super) const fn held()->[Option<u64>;10] {[
    frame(&[(1,size::<Vr>()),(2,size::<Sr>()),(2,size::<D>()),(2,size::<U>()),(5,ao::<D>()),(1,size::<R<D>>())],&[]),
    frame(&[(2,size::<Cr>()),(2,size::<U>()),(3,ao::<D>()),(1,ar::<X>()),(1,size::<R<X>>())],&[]),
    frame(&[(3,size::<Cr>()),(3,size::<U>()),(5,ao::<D>()),(1,ar::<X>()),(1,size::<R<X>>())],&[]),
    frame(&[(7,size::<M>()),(3,size::<Cr>()),(1,size::<L>()),(6,size::<U>()),(3,size::<B>()),(2,ao::<MM>()),(1,size::<M3>()),(1,size::<R<M3>>()),(1,size::<E>())],&[]),
    frame(&[(3,size::<Fr>()),(2,size::<Cr>()),(1,size::<X>()),(1,size::<Lr>()),(1,size::<T>()),(1,size::<Xr>()),(1,size::<U>()),(1,ar::<A>()),(1,size::<Ar>()),(1,size::<W>()),
        (2,size::<Wr>()),(2,ar::<()>()),(6,size::<M>()),(1,ar::<MM>()),(1,ar::<O>()),(1,size::<R<O>>())],&[]),
    frame(&[(1,size::<Fr>()),(3,size::<Cr>()),(1,size::<X>()),(1,size::<Lr>()),(1,size::<T>()),(1,size::<Xr>()),(1,size::<U>()),(1,ar::<A>()),(1,size::<Ar>()),(1,size::<W>()),
        (2,size::<Wr>()),(2,ar::<()>()),(8,size::<M>()),(1,ar::<M3>()),(1,ar::<SC>()),(1,size::<R<SC>>())],&[]),
    frame(&[(1,size::<Fr>()),(5,size::<Cr>()),(2,size::<X>()),(1,size::<Lr>()),(1,size::<T>()),(1,ar::<O>()),(1,ar::<SC>()),(1,size::<IT>()),(1,size::<R<IT>>())],&[]),
    frame(&[(1,size::<Vr>()),(1,size::<Cs>()),(1,size::<D>()),(1,size::<T>()),(1,ar::<()>()),(1,ar::<F>()),(1,size::<Fr>()),(1,ar::<C2>()),(2,size::<C>()),(2,size::<Cr>()),
        (1,ar::<C3>()),(3,size::<C>()),(3,size::<Cr>()),(2,ar::<X>()),(2,size::<Xr>()),(2,size::<D>()),(1,size::<D>()),(1,size::<B>()),(2,ar::<D>()),(3,ao::<D>()),
        (1,ar::<Lg>()),(1,size::<Lr>()),(1,size::<R<IT>>()),(1,ar::<IO>()),(1,size::<R<IO>>())],&[]),
    scalar_finish::<IT>(),host_query_held()
]}
pub(super) const fn all_held()->Option<u64> {sum(&held())}
