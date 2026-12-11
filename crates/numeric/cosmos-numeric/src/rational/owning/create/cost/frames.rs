//! 逐父完整源码对象；仅const。对应已批第三稿§5～10，不把对象和冒机器栈。
use cosmos_foundation::CancellationState;
use cosmos_runtime::{ResourceLedger, LedgerSnapshot, LedgerState};
use cosmos_diagnostics::*;
use super::support::*;

pub(super) const fn plain_api()->Option<u64> {
    frame(&[(2,size::<i128>()),(1,size::<OS>()),(2,size::<R<V>>())],&[])
}
pub(super) const fn cancellable_api()->Option<u64> {
    frame(&[(2,size::<i128>()),(1,size::<&CancellationState>()),(1,size::<OS>()),(2,size::<R<V>>())],&[])
}
pub(super) const fn run()->Option<u64> {
    frame(&[(2,size::<i128>()),(1,size::<OS>()),(9,size::<Option<u64>>()),(1,size::<IF>()),(1,size::<PF>()),(1,size::<T>()),
        (1,size::<R<()>>()),(1,size::<Z>()),(1,size::<EC>()),(2,w()),(2,size::<u32>()),(2,size::<A>()),
        (2,size::<&mut A>()),(1,size::<&mut IF>()),(1,size::<&mut PF>()),(1,f::<B3>()),(2,size::<I>()),
        (1,size::<BG>()),(4,size::<u64>()),(1,r::<ResourceLedger>()),(1,size::<&ResourceLedger>()),
        (1,f::<P>()),(1,f::<V>()),(5,size::<&IF>()),(5,size::<&PF>()),(5,size::<Z>()),(4,size::<()>()),(1,size::<R<V>>())],&[])
}
pub(super) const fn token()->Option<u64> { frame(&[(1,size::<OS>()),(1,size::<&CancellationState>()),(1,size::<T>())],&[]) }
pub(super) const fn inputs()->Option<u64> {
    frame(&[(2,size::<i128>()),(4,size::<&mut A>()),(1,size::<OS>()),(1,size::<T>()),(1,size::<&mut IF>()),
        (2,size::<&mut PF>()),(2,size::<&I>()),(4,size::<&mut Option<u64>>()),(2,r::<I>()),(2,r::<()>()),
        (1,f::<BG>()),(4,w()),(1,size::<B3>()),(1,size::<CR<B3>>()),(6,size::<()>())],&[])
}
pub(super) const fn input_facts()->Option<u64> {
    frame(&[(1,size::<&I>()),(2,size::<&mut Option<u64>>()),(1,size::<&N>()),(1,size::<&[u32]>()),
        (1,size::<usize>()),(1,size::<u64>()),(2,size::<Option<u64>>()),(1,o::<u64>()),(1,size::<R<()>>())],&[])
}
pub(super) const fn borrowed()->Option<u64> {
    frame(&[(1,size::<OS>()),(1,size::<&CancellationState>()),(1,size::<usize>()),(1,size::<u64>()),
        (1,o::<u64>()),(1,w()),(1,size::<CR<u64>>())],&[])
}
pub(super) const fn dynamic_bound()->Option<u64> {
    frame(&[(2,size::<&I>()),(1,r::<C4>()),(4,size::<C>()),(4,size::<&C>()),(1,w()),(2,size::<CR<u64>>())],&[])
}
pub(super) const fn domain_bound()->Option<u64> {
    frame(&[(2,size::<u64>()),(2,r::<C>()),(4,size::<&C>()),(2,w()),(2,size::<CR<u64>>())],&[])
}
pub(super) const fn layout_peak()->Option<u64> {
    frame(&[(4,size::<&C>()),(1,r::<X2>()),(2,size::<X>()),(2,size::<&X>()),(1,r::<CL>()),
        (1,size::<&CL>()),(4,size::<u64>()),(3,o::<u64>()),(1,size::<bool>()),(5,w()),(1,size::<CR<u64>>())],&[])
}
pub(super) const fn control_query()->Option<u64> {
    frame(&[(3,size::<u64>()),(1,r::<u64>()),(1,o::<u64>()),(1,size::<bool>()),(2,w()),(1,size::<CR<u64>>())],&[])
}
pub(super) const fn budget()->Option<u64> {
    frame(&[(2,size::<&I>()),(1,size::<OS>()),(1,size::<&mut PF>()),(4,f::<u64>()),(5,size::<Option<u64>>()),
        (1,size::<usize>()),(5,o::<u64>()),(6,w()),(1,size::<bool>()),(1,size::<EC>()),(1,size::<Z>()),
        (2,size::<NumberFact>()),(1,size::<BG>()),(1,size::<CR<BG>>())],&[])
}
pub(super) const fn prepare()->Option<u64> {
    frame(&[(2,size::<I>()),(1,size::<&ResourceLedger>()),(1,size::<T>()),(2,size::<&I>()),(1,r::<P>()),
        (1,w()),(2,size::<()>()),(1,size::<CR<P>>())],&[])
}
pub(super) const fn publish()->Option<u64> {
    frame(&[(1,size::<P>()),(1,size::<T>()),(1,size::<core::result::Result<V,(Z,P)>>()),(2,size::<V>()),
        (1,size::<(Z,P)>()),(1,size::<Z>()),(1,size::<P>()),(1,w()),(1,size::<()>()),(1,size::<CR<V>>())],&[])
}
pub(super) const fn terminate_before()->Option<u64> {
    frame(&[(1,size::<F>()),(1,size::<&IF>()),(1,size::<&PF>()),(2,size::<Z>()),(1,size::<Resource>()),
        (1,size::<Cleanup>()),(1,size::<()>())],&[])
}
pub(super) const fn terminate_after()->Option<u64> {
    frame(&[(1,size::<F>()),(1,size::<&IF>()),(1,size::<&PF>()),(1,size::<&ResourceLedger>()),(4,size::<Z>()),
        (1,size::<R<()>>()),(3,size::<(Z,Cleanup)>()),(3,size::<Cleanup>()),(1,size::<ErrorFacts>()),
        (1,size::<LedgerSnapshot>()),(1,size::<Option<u64>>()),(1,size::<&Site>()),(1,size::<Resource>()),(1,size::<()>())],&[])
}
pub(super) const fn number_fact()->Option<u64> { frame(&[(1,size::<Option<u64>>()),(1,size::<u64>()),(1,size::<NumberFact>())],&[]) }
pub(super) const fn input_record()->Option<u64> { frame(&[(1,size::<&IF>()),(4,size::<Option<u64>>()),(7,size::<NumberFact>()),(2,size::<Input>())],&[]) }
pub(super) const fn planning_record()->Option<u64> { frame(&[(1,size::<&PF>()),(5,size::<Option<u64>>()),(5,size::<NumberFact>()),(2,size::<Resource>())],&[]) }
pub(super) const fn observed_record()->Option<u64> {
    frame(&[(1,size::<LedgerSnapshot>()),(1,size::<Option<u64>>()),(1,size::<&Site>()),(1,size::<LedgerState>()),
        (1,size::<LedgerStateFact>()),(1,size::<SnapshotMoment>()),(7,size::<u64>()),(2,size::<NumberFact>()),(2,size::<Resource>())],&[])
}
pub(super) const fn error_record()->Option<u64> { frame(&[(1,size::<Z>()),(2,size::<MissingFact>()),(2,size::<ErrorFacts>())],&[]) }
pub(super) const fn report()->Option<u64> {
    frame(&[(1,size::<F>()),(1,size::<&IF>()),(1,size::<Resource>()),(1,size::<Cleanup>()),(1,size::<Z>()),
        (1,size::<Module>()),(1,size::<Site>()),(1,size::<Position>()),(1,size::<Trigger>()),(1,size::<ErrorFacts>()),
        (1,size::<Input>()),(1,size::<Operation>()),(1,size::<Publication>()),(1,size::<TerminalFailureFacts>()),
        (1,size::<&TerminalFailureFacts>()),(1,size::<ReportOutcome>()),(1,size::<()>())],&[])
}
