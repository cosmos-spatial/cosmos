//! 完整类型的费用别名；静态寿命只用于size_of，不形成实际借用。
#![allow(dead_code)]
use crate::{NaturalRef,IntegerRef,RationalRef,NaturalCapacity,IntegerSign};
use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_memory::{BufferLayout,LoanBuffer,Building,Frozen,SharedBuffer};
use cosmos_runtime::{BudgetedBuffer,PreparedResult,ResourceLedger};
use super::super::sealed::{CheckedPacked,PreparedRational,Rational};
pub(super) type U=usize; pub(super) type D=u64; pub(super) type B=bool; pub(super) type E=Error;
pub(super) type T=CancellationToken<'static>; pub(super) type G=IntegerSign; pub(super) type O=core::cmp::Ordering;
pub(super) type N=NaturalRef<'static>; pub(super) type I=IntegerRef<'static>; pub(super) type F=RationalRef<'static,'static>;
pub(super) type C=NaturalCapacity; pub(super) type X=BufferLayout<u32>; pub(super) type W=LoanBuffer<'static,u32>;
pub(super) type A=BudgetedBuffer<'static,u32,Building>; pub(super) type Z=BudgetedBuffer<'static,u32,Frozen>;
pub(super) type K=CheckedPacked<'static>; pub(super) type P=PreparedRational<'static>; pub(super) type P0=PreparedResult<'static,u32>;
pub(super) type S=SharedBuffer<u32>; pub(super) type V=Rational;
pub(super) type Ir=&'static I; pub(super) type Nr=&'static N; pub(super) type Fr=&'static F; pub(super) type Cr=&'static C;
pub(super) type Xr=&'static X; pub(super) type Lr=&'static ResourceLedger; pub(super) type Ar=&'static mut A;
pub(super) type Zr=&'static Z; pub(super) type Wr=&'static mut W; pub(super) type Ur=&'static mut U;
pub(super) type Sr=&'static S; pub(super) type Vr=&'static V; pub(super) type L=&'static[u32]; pub(super) type M=&'static mut[u32];
pub(super) type XX=(X,X); pub(super) type C4=(C,C,C,C); pub(super) type LL=(L,L); pub(super) type MM=(M,M); pub(super) type M4=(M,M,M,M);
pub(super) type XUU=(X,U,U); pub(super) type R<Y>=Result<Y>; pub(super) type FR<Y,Z>=core::result::Result<Y,(Error,Z)>;
