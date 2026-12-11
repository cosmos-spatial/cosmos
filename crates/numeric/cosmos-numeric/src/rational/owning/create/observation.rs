//! 仅测试固定一条完整有限事实镜像；真实report始终执行，不建立生产状态。
use core::cell::Cell;
use cosmos_foundation::Error;
use cosmos_diagnostics::*;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum Number { Known(u64), Unavailable, NotApplicable }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum Place { Unavailable, NotApplicable, Vertex(u64), Edge(u64), Original(u64), Tree(u64), Limb(u64), Result(u64), SignedResult(i64) }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum Cause { Unavailable, NotApplicable, Add(u64,u64), Budget(Number,Number), Zero }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) struct Original { pub(super) error: Error, pub(super) stage: MissingFact, pub(super) index: MissingFact }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum Clean { Unavailable, NotStarted, InProgress, NoStorage, Completed, Error(Original) }
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum Resources {
    Plan([Number;5]),
    Observed {state:LedgerStateFact,moment:SnapshotMoment,book:[u64;7],request:Number,planned:Number},
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) struct Record {
    pub(super) original: Original, pub(super) operation: Operation, pub(super) module: Module,
    pub(super) site: Site, pub(super) position: Place, pub(super) trigger: Cause,
    pub(super) input: [Number;7], pub(super) resource: Resources,
    pub(super) publication: Publication, pub(super) cleanup: Clean, pub(super) outcome: Option<ReportOutcome>,
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum Phase { Disabled, Armed, InFlight, Complete }
#[derive(Clone,Copy)]
struct State {phase:Phase,before:u32,after:u32,record:Option<Record>,fault:bool}
const DISABLED:State=State {phase:Phase::Disabled,before:0,after:0,record:None,fault:false};
std::thread_local! { static STATE:Cell<State>=const {Cell::new(DISABLED)}; }

fn number(value:&NumberFact)->Number {match value {NumberFact::Known(v)=>Number::Known(*v),NumberFact::Unavailable=>Number::Unavailable,NumberFact::NotApplicable=>Number::NotApplicable}}
fn original(value:&ErrorFacts)->Original {Original {error:value.error,stage:value.stage_if_absent,index:value.index_if_absent}}
fn project(facts:&TerminalFailureFacts)->Option<Record> {
    let position=match &facts.position {Position::Unavailable=>Place::Unavailable,Position::NotApplicable=>Place::NotApplicable,
        Position::GraphVertex(v)=>Place::Vertex(*v),Position::GraphEdge(v)=>Place::Edge(*v),Position::OriginalOccurrence(v)=>Place::Original(*v),
        Position::TreeNode(v)=>Place::Tree(*v),Position::NumericLimb(v)=>Place::Limb(*v),Position::ResultIndex(v)=>Place::Result(*v),
        Position::SignedResultIndex(v)=>Place::SignedResult(*v)};
    let trigger=match &facts.trigger {Trigger::Unavailable=>Cause::Unavailable,Trigger::NotApplicable=>Cause::NotApplicable,
        Trigger::ZeroDivisor=>Cause::Zero,Trigger::CheckedAddOverflow {left,right}=>Cause::Add(*left,*right),
        Trigger::ByteBudget {requested,available}=>Cause::Budget(number(requested),number(available)),_=>return None};
    let input=match &facts.input {Input::NaturalPair {left_bits,right_bits,left_limbs,right_limbs,output_bit_limit,output_slots,initialized_slots}=>
        [number(left_bits),number(right_bits),number(left_limbs),number(right_limbs),number(output_bit_limit),number(output_slots),number(initialized_slots)],_=>return None};
    let resource=match &facts.resource {
        Resource::WorkingSetPlan {borrowed,control,dynamic_peak,reserved,limit}=>Resources::Plan([number(borrowed),number(control),number(dynamic_peak),number(reserved),number(limit)]),
        Resource::ObservedWithPlan {state,moment,borrowed,control,used,pending,reserved,high_water,limit,current_request,planned_dynamic_peak}=>
            Resources::Observed {state:*state,moment:*moment,book:[*borrowed,*control,*used,*pending,*reserved,*high_water,*limit],request:number(current_request),planned:number(planned_dynamic_peak)},
        _=>return None,
    };
    let cleanup=match &facts.cleanup {Cleanup::Unavailable=>Clean::Unavailable,Cleanup::NotStarted=>Clean::NotStarted,Cleanup::InProgress=>Clean::InProgress,
        Cleanup::NoStorageAcquired=>Clean::NoStorage,Cleanup::Completed=>Clean::Completed,Cleanup::ErrorReturned(v)=>Clean::Error(original(v))};
    Some(Record {original:original(&facts.original),operation:facts.operation,module:facts.module,site:facts.site,position,trigger,input,resource,
        publication:facts.publication,cleanup,outcome:None})
}

/// 非观察调用不做记录；协议错误保留首记录并置错，绝不阻止真实report。
pub(super) fn before(facts:&TerminalFailureFacts) {
    STATE.with(|cell| {let mut state=cell.get(); if state.phase==Phase::Disabled{return;}
        state.before=match state.before.checked_add(1){Some(v)=>v,None=>{state.fault=true;state.before}};
        if state.phase==Phase::Armed {state.record=project(facts);if state.record.is_none(){state.fault=true;}state.phase=Phase::InFlight;}
        else {state.fault=true;} cell.set(state);
    });
}
/// 记录真实完整Outcome；重入、重复和乱序不能覆盖首条或静默通过。
pub(super) fn after(outcome:ReportOutcome) {
    STATE.with(|cell| {let mut state=cell.get();if state.phase==Phase::Disabled{return;}
        state.after=match state.after.checked_add(1){Some(v)=>v,None=>{state.fault=true;state.after}};
        if state.phase==Phase::InFlight {if let Some(mut record)=state.record {record.outcome=Some(outcome);state.record=Some(record);}state.phase=Phase::Complete;}
        else {state.fault=true;}cell.set(state);
    });
}
pub(super) struct Guard;
impl Guard {
    pub(super) fn arm()->Self {STATE.with(|cell| {assert_eq!(cell.get().phase,Phase::Disabled);cell.set(State {phase:Phase::Armed,..DISABLED});});Self}
    fn take(&self)->State {STATE.with(|cell|cell.replace(DISABLED))}
    pub(super) fn finish(self)->Record {let state=self.take();assert!(!state.fault);assert_eq!(state.phase,Phase::Complete);assert_eq!((state.before,state.after),(1,1));state.record.expect("完整首记录")}
    pub(super) fn finish_silent(self) {let state=self.take();assert!(!state.fault);assert_eq!(state.phase,Phase::Armed);assert_eq!((state.before,state.after),(0,0));assert!(state.record.is_none());}
}
impl Drop for Guard {fn drop(&mut self){STATE.with(|cell|cell.set(DISABLED));}}

#[test]
fn fixed_observer_detects_duplicate_reentry_order_and_resets() {
    let guard=Guard::arm();after(ReportOutcome::SuppressedCancellation);let state=guard.take();assert!(state.fault);drop(guard);
    let guard=Guard::arm();STATE.with(|cell|cell.set(State {phase:Phase::InFlight,before:u32::MAX,..DISABLED}));
    let input=super::types::RationalCreationInputFacts {numerator_bits:None,numerator_limbs:None,denominator_bits:None,denominator_limbs:None};
    let facts=TerminalFailureFacts {original:super::facts::creation_error_facts(Error::new(cosmos_foundation::ErrorCode::Cancelled)),operation:Operation::RationalNormalize,
        module:Module::Numeric,site:Site::Commit,position:Position::NotApplicable,trigger:Trigger::Unavailable,input:super::facts::creation_input_record(&input),
        resource:Resource::WorkingSetPlan {borrowed:NumberFact::Unavailable,control:NumberFact::Unavailable,dynamic_peak:NumberFact::Unavailable,reserved:NumberFact::Unavailable,limit:NumberFact::Unavailable},
        publication:Publication::NotPublished,cleanup:Cleanup::Completed};
    before(&facts);let state=guard.take();assert!(state.fault);assert_eq!(state.before,u32::MAX);drop(guard);
    let guard=Guard::arm();before(&facts);let first=STATE.with(|cell|cell.get().record);before(&facts);after(ReportOutcome::SuppressedCancellation);after(ReportOutcome::SuppressedCancellation);
    let state=guard.take();assert!(state.fault);assert_eq!(state.record.map(|mut r|{r.outcome=None;r}),first);drop(guard);
    {let _guard=Guard::arm();before(&facts);}
    Guard::arm().finish_silent();
}
