//! 按已批逐父对象清单手写；完整类型/u128计算，不读取生产帧或项表。
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,LedgerState};
use cosmos_memory::{BufferLayout,SharedControlLayout};
use cosmos_diagnostics::*;
use crate::{IntegerRef,NaturalRef,NaturalCapacity,PreparedRational,Rational};
use crate::rational::owning::create::types::*;
type IF=RationalCreationInputFacts;type PF=RationalCreationPlanningFacts;type BG=RationalCreationBudget;type F=RationalCreationFailure;
type I=IntegerRef<'static>;type P=PreparedRational<'static>;type OS=Option<&'static CancellationState>;
type C=NaturalCapacity;type X=BufferLayout<u32>;type CL=SharedControlLayout<u32>;type B3=(I,I,BG);
type R<Y>=core::result::Result<Y,Error>;type CR<Y>=CreationResult<Y>;
fn bytes<T>()->u128 {core::mem::size_of::<T>() as u128}
fn scaled<T>(count:u128)->u128 {count.checked_mul(bytes::<T>()).expect("独立u128乘积")}
fn sum(values:&[u128])->u128 {values.iter().try_fold(0_u128,|sum,value|sum.checked_add(*value)).expect("独立u128和")}
// 下列独立缩写只展开文稿中的完整接收、臂目标和外目标，不调用生产r/f/o/w。
fn received<Y>()->u128 {sum(&[bytes::<R<Y>>(),bytes::<Y>(),bytes::<Y>(),bytes::<Error>()])}
fn carried<Y>()->u128 {sum(&[bytes::<CR<Y>>(),bytes::<Y>(),bytes::<Y>(),bytes::<F>()])}
fn checked<Y>()->u128 {sum(&[bytes::<Option<Y>>(),bytes::<Y>(),bytes::<Y>(),bytes::<ErrorCode>(),bytes::<Error>()])}
fn failure()->u128 {sum(&[bytes::<Module>(),bytes::<Site>(),bytes::<Position>(),bytes::<Trigger>(),bytes::<F>()])}

pub(super) fn held()->[u128;22] {
    [
        sum(&[scaled::<i128>(2),bytes::<OS>(),scaled::<R<Rational>>(2)]),
        sum(&[scaled::<i128>(2),bytes::<&CancellationState>(),bytes::<OS>(),scaled::<R<Rational>>(2)]),
        sum(&[scaled::<i128>(2),bytes::<OS>(),scaled::<Option<u64>>(9),bytes::<IF>(),bytes::<PF>(),bytes::<CancellationToken<'static>>(),
            bytes::<R<()>>(),bytes::<Error>(),bytes::<ErrorCode>(),2*failure(),scaled::<u32>(2),scaled::<[u32;4]>(2),
            scaled::<&mut [u32;4]>(2),bytes::<&mut IF>(),bytes::<&mut PF>(),carried::<B3>(),scaled::<I>(2),bytes::<BG>(),
            scaled::<u64>(4),received::<ResourceLedger>(),bytes::<&ResourceLedger>(),carried::<P>(),carried::<Rational>(),
            scaled::<&IF>(5),scaled::<&PF>(5),scaled::<Error>(5),scaled::<()>(4),bytes::<R<Rational>>()]),
        sum(&[bytes::<OS>(),bytes::<&CancellationState>(),bytes::<CancellationToken<'static>>()]),
        sum(&[scaled::<i128>(2),scaled::<&mut [u32;4]>(4),bytes::<OS>(),bytes::<CancellationToken<'static>>(),bytes::<&mut IF>(),
            scaled::<&mut PF>(2),scaled::<&I>(2),scaled::<&mut Option<u64>>(4),2*received::<I>(),2*received::<()>(),
            carried::<BG>(),4*failure(),bytes::<B3>(),bytes::<CR<B3>>(),scaled::<()>(6)]),
        sum(&[bytes::<&I>(),scaled::<&mut Option<u64>>(2),bytes::<&NaturalRef<'static>>(),bytes::<&[u32]>(),bytes::<usize>(),
            bytes::<u64>(),scaled::<Option<u64>>(2),checked::<u64>(),bytes::<R<()>>()]),
        sum(&[bytes::<OS>(),bytes::<&CancellationState>(),bytes::<usize>(),bytes::<u64>(),checked::<u64>(),failure(),bytes::<CR<u64>>()]),
        sum(&[scaled::<&I>(2),received::<(C,C,C,C)>(),scaled::<C>(4),scaled::<&C>(4),failure(),scaled::<CR<u64>>(2)]),
        sum(&[scaled::<u64>(2),2*received::<C>(),scaled::<&C>(4),2*failure(),scaled::<CR<u64>>(2)]),
        sum(&[scaled::<&C>(4),received::<(X,X)>(),scaled::<X>(2),scaled::<&X>(2),received::<CL>(),bytes::<&CL>(),
            scaled::<u64>(4),3*checked::<u64>(),bytes::<bool>(),5*failure(),bytes::<CR<u64>>()]),
        sum(&[scaled::<u64>(3),received::<u64>(),checked::<u64>(),bytes::<bool>(),2*failure(),bytes::<CR<u64>>()]),
        sum(&[scaled::<&I>(2),bytes::<OS>(),bytes::<&mut PF>(),4*carried::<u64>(),scaled::<Option<u64>>(5),bytes::<usize>(),
            5*checked::<u64>(),6*failure(),bytes::<bool>(),bytes::<ErrorCode>(),bytes::<Error>(),scaled::<NumberFact>(2),bytes::<BG>(),bytes::<CR<BG>>()]),
        sum(&[scaled::<I>(2),bytes::<&ResourceLedger>(),bytes::<CancellationToken<'static>>(),scaled::<&I>(2),received::<P>(),
            failure(),scaled::<()>(2),bytes::<CR<P>>()]),
        sum(&[bytes::<P>(),bytes::<CancellationToken<'static>>(),bytes::<core::result::Result<Rational,(Error,P)>>(),scaled::<Rational>(2),
            bytes::<(Error,P)>(),bytes::<Error>(),bytes::<P>(),failure(),bytes::<()>(),bytes::<CR<Rational>>()]),
        sum(&[bytes::<F>(),bytes::<&IF>(),bytes::<&PF>(),scaled::<Error>(2),bytes::<Resource>(),bytes::<Cleanup>(),bytes::<()>()]),
        sum(&[bytes::<F>(),bytes::<&IF>(),bytes::<&PF>(),bytes::<&ResourceLedger>(),scaled::<Error>(4),bytes::<R<()>>(),
            scaled::<(Error,Cleanup)>(3),scaled::<Cleanup>(3),bytes::<ErrorFacts>(),bytes::<LedgerSnapshot>(),bytes::<Option<u64>>(),
            bytes::<&Site>(),bytes::<Resource>(),bytes::<()>()]),
        sum(&[bytes::<Option<u64>>(),bytes::<u64>(),bytes::<NumberFact>()]),
        sum(&[bytes::<&IF>(),scaled::<Option<u64>>(4),scaled::<NumberFact>(7),scaled::<Input>(2)]),
        sum(&[bytes::<&PF>(),scaled::<Option<u64>>(5),scaled::<NumberFact>(5),scaled::<Resource>(2)]),
        sum(&[bytes::<LedgerSnapshot>(),bytes::<Option<u64>>(),bytes::<&Site>(),bytes::<LedgerState>(),bytes::<LedgerStateFact>(),
            bytes::<SnapshotMoment>(),scaled::<u64>(7),scaled::<NumberFact>(2),scaled::<Resource>(2)]),
        sum(&[bytes::<Error>(),scaled::<MissingFact>(2),scaled::<ErrorFacts>(2)]),
        sum(&[bytes::<F>(),bytes::<&IF>(),bytes::<Resource>(),bytes::<Cleanup>(),bytes::<Error>(),bytes::<Module>(),bytes::<Site>(),bytes::<Position>(),
            bytes::<Trigger>(),bytes::<ErrorFacts>(),bytes::<Input>(),bytes::<Operation>(),bytes::<Publication>(),bytes::<TerminalFailureFacts>(),
            bytes::<&TerminalFailureFacts>(),bytes::<ReportOutcome>(),bytes::<()>()]),
    ]
}
pub(super) fn called()->[Option<u64>;15] {
    [crate::cost::i128_input_control_cost(),crate::natural_representation_control_cost(),crate::integer_representation_control_cost(),
        crate::rational_normalization_control_cost(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u32>(),
        cosmos_memory::shared_control_layout_control_cost::<u32>(),cosmos_foundation::error_new_control_cost(),cosmos_foundation::checked_usize_to_u64_control_cost(),
        cosmos_foundation::checked_u64_binary_control_cost(),cosmos_foundation::cancellation_token_creation_control_cost(),cosmos_runtime::resource_entry_static_control_cost::<u32>(),
        crate::rational::owning::cost::rational_owning_creation_preflight_control_cost(),cosmos_diagnostics::terminal_failure_report_control_cost(),
        u64::try_from(sum(&[bytes::<I>(),bytes::<()>()])).ok(),u64::try_from(bytes::<usize>()).ok()]
}
pub(super) fn parts()->(u64,u64,u64) {
    let h=sum(&held());let k=called().into_iter().map(|v|u128::from(v.expect("真实必需来源"))).max().unwrap();
    (u64::try_from(h).unwrap(),u64::try_from(k).unwrap(),u64::try_from(h.checked_add(k).unwrap()).unwrap())
}
