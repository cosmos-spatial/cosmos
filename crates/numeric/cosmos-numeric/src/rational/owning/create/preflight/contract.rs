//! G02：真实两阶段接缝，不能伪称在无钩子的P05内安排并发取消。
use cosmos_foundation::{CancellationState, Error, ErrorCode};
use super::super::{input::bind_i128, facts::{capture_integer_input_facts,creation_input_record},contract::input_facts};
#[test]
fn partial_input_facts_survive_second_bind_cancel() {
    let state=CancellationState::new();let mut n=[0;4];let mut d=[0;4];let mut facts=input_facts();
    let numerator=bind_i128(6,&mut n,state.token()).unwrap();
    capture_integer_input_facts(&numerator,&mut facts.numerator_bits,&mut facts.numerator_limbs).unwrap();
    state.request_cancel();let error=match bind_i128(15,&mut d,state.token()){Err(error)=>error,Ok(_)=>panic!("第二次绑定忽略取消")};
    drop(numerator);assert_eq!(error,Error::new(ErrorCode::Cancelled));
    assert_eq!((facts.numerator_bits,facts.numerator_limbs,facts.denominator_bits,facts.denominator_limbs),(Some(3),Some(1),None,None));
    match creation_input_record(&facts) {cosmos_diagnostics::Input::NaturalPair {left_bits,left_limbs,right_bits,right_limbs,..}=>{
        assert_eq!(left_bits,cosmos_diagnostics::NumberFact::Known(3));assert_eq!(left_limbs,cosmos_diagnostics::NumberFact::Known(1));
        assert_eq!(right_bits,cosmos_diagnostics::NumberFact::Unavailable);assert_eq!(right_limbs,cosmos_diagnostics::NumberFact::Unavailable);
    },_=>panic!("输入记录分类错误")}
}
