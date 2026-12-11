//! G01及测试公用构造；只检查新消费者，不重复旧数值矩阵。
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage};
use crate::{Rational, IntegerSign};
use super::{api::*, observation::{Guard, Cause, Clean, Resources, Number}, types::*};

pub(super) fn created<T>(result:CreationResult<T>)->T {match result {Ok(value)=>value,Err(failure)=>panic!("准备失败：{:?}",failure.error)}}
pub(super) fn input_facts()->RationalCreationInputFacts {RationalCreationInputFacts {numerator_bits:None,numerator_limbs:None,denominator_bits:None,denominator_limbs:None}}
pub(super) fn planning_facts()->RationalCreationPlanningFacts {RationalCreationPlanningFacts {borrowed:None,control:None,dynamic_peak:None,reserved:None,limit:None}}
pub(super) fn check(value:&Rational,sign:IntegerSign,numerator:&[u32],denominator:&[u32]) {
    let view=value.as_ref(CancellationToken::empty()).unwrap();
    assert!(matches!((view.numerator().sign(),sign),
        (IntegerSign::Negative,IntegerSign::Negative)|(IntegerSign::Zero,IntegerSign::Zero)|(IntegerSign::Positive,IntegerSign::Positive)));
    assert_eq!(view.numerator().magnitude().limbs(),numerator);assert_eq!(view.denominator().limbs(),denominator);
}

#[test]
fn public_i128_domain_and_zero_order() {
    let guard=Guard::arm();let value=create_rational_from_i128(6,15).unwrap();guard.finish_silent();check(&value,IntegerSign::Positive,&[2],&[5]);drop(value);
    let value={let state=CancellationState::new();let guard=Guard::arm();let value=create_rational_from_i128_with_cancellation(2,-8,&state).unwrap();guard.finish_silent();value};
    check(&value,IntegerSign::Negative,&[1],&[4]);drop(value);
    let guard=Guard::arm();let value=create_rational_from_i128(0,-8).unwrap();guard.finish_silent();check(&value,IntegerSign::Zero,&[],&[1]);drop(value);
    let guard=Guard::arm();let value=create_rational_from_i128(i128::MIN,-1).unwrap();guard.finish_silent();check(&value,IntegerSign::Positive,&[0,0,0,0x80000000],&[1]);drop(value);
    for numerator in [0,7] {
        let guard=Guard::arm();let error=match create_rational_from_i128(numerator,0){Err(error)=>error,Ok(_)=>panic!("零分母被接受")};
        let record=guard.finish();assert_eq!(error,Error {code:ErrorCode::ContractMismatch,stage:Some(ErrorStage::InputValidation),input_index:None});
        assert_eq!(record.original.error,error);assert_eq!(record.trigger,Cause::Zero);assert_eq!(record.cleanup,Clean::NoStorage);
        assert_eq!(record.resource,Resources::Plan([Number::Unavailable;5]));
        assert_eq!(&record.input[..4],&[Number::Unavailable;4]);
    }
    let state=CancellationState::new();state.request_cancel();let guard=Guard::arm();
    let error=match create_rational_from_i128_with_cancellation(0,0,&state){Err(error)=>error,Ok(_)=>panic!("取消被忽略")};
    let record=guard.finish();assert_eq!(error,Error::new(ErrorCode::Cancelled));assert_eq!(record.original.error,error);
    assert_eq!(record.outcome,Some(cosmos_diagnostics::ReportOutcome::SuppressedCancellation));assert_eq!(record.trigger,Cause::Unavailable);
}
