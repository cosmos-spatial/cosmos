//! 共用11父与七Δ的独立u128手写槽；不读取生产H生成期望。
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationToken as Tok};
use cosmos_diagnostics::*;
use cosmos_graph_schema::{DirectedRenumberingRequest as Req,DirectedGraphSource as Src,DirectedRenumberedGraphLayout as Layout,VertexKind as V,EdgeKind as E};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::{BufferLayout as X,Building,Frozen};
use cosmos_runtime::{ResourceLedger as LD,BudgetedBuffer};
use crate::renumbered_graph::observed::{FailureSlot as FS,ObservedGraphFailure as OF};
fn z<T>()->u128{core::mem::size_of::<T>()as u128}
type B64=BudgetedBuffer<'static,u64,Building>;type B8=BudgetedBuffer<'static,u8,Building>;type F64=BudgetedBuffer<'static,u64,Frozen>;type Shape=(u64,u64,u64,u64,u64);
type MV=PermutationView<'static,'static,'static,'static,V>;type ME=PermutationView<'static,'static,'static,'static,E>;
pub(super) fn helpers()->[u128;11]{[
 z::<usize>()+z::<Option<u64>>()+z::<u64>()+z::<NumberFact>(),
 z::<Option<u64>>()+z::<u64>()+z::<NumberFact>(),
 z::<u64>()+2*z::<usize>()+3*z::<NumberFact>()+z::<Input>(),
 z::<u64>()+z::<Option<u64>>()+2*z::<usize>()+6*z::<NumberFact>()+z::<Input>(),
 2*z::<u64>()+3*z::<Option<u64>>()+5*z::<NumberFact>()+z::<Input>(),
 z::<PropertyDomain>()+z::<PropertyCoverage>()+z::<Option<u64>>()+2*z::<usize>()+z::<Option<usize>>()+3*z::<NumberFact>()+z::<Input>(),
 z::<GraphOriginCarrier>()+z::<Option<u64>>()+z::<u64>()+2*z::<usize>()+4*z::<NumberFact>()+z::<Input>(),
 z::<GraphReferenceKind>()+2*z::<Option<u64>>()+2*z::<usize>()+z::<Option<usize>>()+4*z::<NumberFact>()+z::<Input>(),
 z::<&mut FS>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()+z::<bool>()+z::<OF>()+z::<FS>()+z::<()>(),
 z::<&Req>()+z::<&Src>()+z::<&Domain<V>>()+z::<&Domain<E>>()+2*z::<u64>()+2*z::<&[u64]>()+2*z::<usize>()+z::<Option<u64>>()+z::<Input>(),
 z::<Error>()+z::<ErrorCode>()+z::<bool>()+z::<Trigger>(),
]}
pub(super) fn w()->u128{z::<&mut FS>()+z::<Module>()+z::<Site>()+z::<Position>()+z::<Trigger>()+z::<Input>()+z::<NumberFact>()}
pub(super) fn topology()->u128{w()+z::<&Req>()}
fn alloc<T:cosmos_memory::BufferElement>()->u128{z::<&X<T>>()+z::<u64>()+z::<NumberFact>()}
fn p<T>()->u128{z::<&mut FS>()+z::<T>()+z::<Error>()}
pub(super) fn deltas()->[u128;7]{
 let g=topology();let end=w()+z::<u64>()+2*z::<usize>();let sf=w()+z::<PropertyDomain>()+z::<PropertyCoverage>()+z::<Option<u64>>()+z::<usize>()+z::<Option<usize>>();let sp=sf+z::<usize>();
 let oa=w()+2*z::<u64>()+3*z::<Option<u64>>();let oc=w()+z::<GraphOriginCarrier>()+z::<Option<u64>>()+z::<u64>()+2*z::<usize>();let rf=w()+z::<GraphReferenceKind>()+2*z::<Option<u64>>()+z::<usize>()+z::<Option<usize>>();let rp=rf+z::<usize>();
 [
 z::<&mut FS>()+z::<()>()+z::<Shape>()+z::<Layout>()+2*z::<X<u64>>()+z::<usize>()+z::<u64>()+3*z::<X<u8>>()+2*z::<B64>()+3*z::<B8>()+15*z::<Error>()+p::<F64>()+17*g+2*alloc::<u64>()+3*alloc::<u8>()+z::<Error>(),
 z::<&mut FS>()+z::<()>()+z::<Shape>()+z::<X<u64>>()+3*z::<B64>()+z::<Src>()+7*z::<Error>()+2*p::<()>()+8*g+end+3*alloc::<u64>()+2*z::<usize>()+2*z::<NumberFact>(),
 z::<&mut FS>()+2*z::<()>()+z::<Shape>()+z::<MV>()+z::<ME>()+5*z::<Error>()+5*g,
 z::<&mut FS>()+8*z::<()>()+z::<Shape>()+z::<MV>()+z::<ME>()+11*z::<Error>()+3*p::<()>()+11*g,
 z::<&mut FS>()+8*z::<()>()+2*z::<X<u64>>()+4*z::<B64>()+14*z::<Error>()+8*g+2*sf+4*sp+4*alloc::<u64>(),
 z::<&mut FS>()+6*z::<()>()+4*z::<u64>()+4*z::<X<u64>>()+4*z::<B64>()+18*z::<Error>()+13*g+oa+4*oc+4*alloc::<u64>()+4*z::<u64>(),
 z::<&mut FS>()+5*z::<()>()+2*z::<X<u64>>()+2*z::<B64>()+9*z::<Error>()+6*g+rf+2*rp+2*alloc::<u64>(),
 ]
}
pub(super) fn wrapper()->u128{z::<&Req>()+z::<&LD>()+z::<Tok>()+z::<FS>()+z::<&mut FS>()+2*z::<R<cosmos_graph_checker::PreparedDirectedRenumberedGraph>>()}
