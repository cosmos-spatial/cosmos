//! 第三A十四个H逐项转录；P2/P3保留原体且额外槽明确为保守覆盖。
use crate::cost::arithmetic::{frame,size};
use super::{types::*,support::{ar,ao,af}};
pub(super) const fn held()->[Option<u64>;14] {[
    frame(&[(4,size::<Cr>()),(4,size::<U>()),(8,ao::<D>()),(2,ar::<X>()),(1,size::<XX>()),(1,size::<R<XX>>())],&[]),
    frame(&[(4,size::<M>()),(2,size::<Cr>()),(1,size::<L>()),(4,size::<U>()),(2,size::<B>()),(1,ao::<MM>()),(1,size::<MM>()),(1,size::<R<MM>>()),(1,size::<E>())],&[]),
    frame(&[(10,size::<M>()),(2,size::<Cr>()),(1,size::<L>()),(6,size::<U>()),(4,size::<B>()),(3,ao::<MM>()),(1,size::<M4>()),(1,size::<R<M4>>()),(1,size::<E>())],&[]),
    frame(&[(2,size::<Ir>()),(14,size::<M>()),(4,size::<Cr>()),(1,size::<X>()),(1,size::<Lr>()),(1,size::<T>()),(1,size::<Xr>()),(1,size::<U>()),
        (1,ar::<A>()),(1,size::<Ar>()),(1,size::<W>()),(2,size::<Wr>()),(2,ar::<()>()),(1,ar::<M4>()),(1,ar::<F>()),(1,size::<R<F>>())],&[]),
    frame(&[(1,size::<Fr>()),(1,size::<Ir>()),(2,size::<Nr>()),(2,size::<L>()),(2,size::<U>()),(3,ao::<D>()),(1,ar::<X>()),(1,size::<XUU>()),(1,size::<R<XUU>>())],&[]),
    frame(&[(1,size::<L>()),(2,size::<Wr>()),(1,size::<Ur>()),(1,size::<T>()),(7,size::<U>()),(4,size::<B>()),(2,ar::<()>()),(1,ar::<u32>()),(1,size::<E>()),(1,size::<R<B>>())],&[]),
    frame(&[(1,size::<L>()),(2,size::<Wr>()),(1,size::<Ur>()),(1,size::<T>()),(1,size::<U>()),(1,ar::<B>()),(1,size::<R<()>>())],&[]),
    frame(&[(1,size::<Fr>()),(1,size::<Lr>()),(1,size::<T>()),(1,ar::<XUU>()),(1,size::<X>()),(3,size::<U>()),(1,size::<Xr>()),(1,ar::<A>()),(1,size::<Ar>()),
        (1,size::<W>()),(2,size::<Wr>()),(1,size::<Ir>()),(2,size::<Nr>()),(2,size::<L>()),(3,ar::<()>()),(1,af::<Z,A>()),(1,af::<K,Z>()),(1,size::<R<K>>())],&[]),
    frame(&[(1,size::<Fr>()),(1,size::<Z>()),(1,size::<T>()),(1,ar::<()>()),(1,ar::<XUU>()),(1,size::<X>()),(1,size::<Xr>()),(6,size::<U>()),(3,size::<B>()),
        (2,size::<Zr>()),(3,size::<L>()),(1,ao::<LL>()),(2,ar::<N>()),(4,size::<Nr>()),(1,size::<Ir>()),(1,size::<G>()),(2,ar::<O>()),
        (1,size::<K>()),(1,size::<E>()),(1,size::<(E,Z)>()),(1,size::<FR<K,Z>>())],&[]),
    frame(&[(1,size::<K>()),(1,size::<T>()),(1,ar::<()>()),(2,size::<(E,K)>()),(1,size::<Z>()),(1,size::<G>()),(2,size::<U>()),(1,af::<P0,Z>()),
        (1,size::<P>()),(1,size::<K>()),(1,size::<FR<P,K>>())],&[]),
    frame(&[(2,size::<Ir>()),(1,size::<Lr>()),(1,size::<T>()),(2,ar::<()>()),(1,ar::<C4>()),(4,size::<C>()),(4,size::<Cr>()),(1,ar::<XX>()),(2,size::<X>()),
        (1,size::<Xr>()),(1,size::<U>()),(1,ar::<A>()),(1,size::<Ar>()),(1,size::<W>()),(2,size::<Wr>()),(6,size::<M>()),(1,ar::<MM>()),
        (1,ar::<F>()),(1,size::<Fr>()),(1,ar::<K>()),(1,af::<P,K>()),(1,size::<R<P>>())],&[]),
    frame(&[(1,size::<P>()),(1,size::<T>()),(1,ar::<()>()),(2,size::<(E,P)>()),(1,size::<P0>()),(1,size::<G>()),(2,size::<U>()),(1,af::<S,P0>()),
        (1,size::<V>()),(1,size::<P>()),(1,size::<FR<V,P>>())],&[]),
    frame(&[(1,size::<Vr>()),(1,size::<T>()),(1,ar::<()>()),(2,size::<Sr>()),(3,size::<L>()),(5,size::<U>()),(4,size::<B>()),(1,ao::<LL>()),
        (2,ar::<N>()),(1,size::<G>()),(1,ar::<I>()),(1,size::<F>()),(1,size::<E>()),(1,size::<R<F>>())],&[]),
    frame(&[(1,size::<Vr>()),(1,size::<Sr>()),(1,ar::<S>()),(1,size::<G>()),(2,size::<U>()),(1,size::<V>()),(1,size::<R<V>>())],&[])
]}
pub(super) const fn query()->Option<u64> {frame(&[(4,ao::<D>()),(5,ar::<D>()),(1,size::<R<D>>())],&[])}
pub(super) const fn combine()->Option<u64> {frame(&[(7,size::<D>()),(1,size::<B>()),(1,ao::<D>()),(1,size::<R<D>>())],&[])}
