//! 准确手列位权及写前拒绝；不以生产减法生成期望。

use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{NaturalCapacity,natural_from_canonical_limbs,natural_sub_capacity,sub_natural};

fn code<T>(result: Result<T>, expected: ErrorCode) {
    match result { Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功") }
}

fn difference_matches(left:&[u32],right:&[u32],expected:&[u32]) {
    let a=natural_from_canonical_limbs(left,CancellationToken::empty()).unwrap();
    let b=natural_from_canonical_limbs(right,CancellationToken::empty()).unwrap();
    let capacity=natural_sub_capacity(&a).unwrap();
    let mut output=[0xdead_beef_u32;8];
    let result=sub_natural(&a,&b,&mut output,&capacity,CancellationToken::empty()).unwrap();
    assert_eq!(result.limbs(),expected);
    assert_eq!(result.bit_len(),if expected.is_empty(){1}else{32*(expected.len() as u64-1)+u64::from(32-expected[expected.len()-1].leading_zeros())});
}

#[test]
fn exact_zero_asymmetric_long_borrow_and_beta_wrap_regression_with_dirty_output() {
    difference_matches(&[],&[],&[]);difference_matches(&[7,1],&[],&[7,1]);
    difference_matches(&[7,1],&[7,1],&[]);difference_matches(&[0,1],&[1],&[u32::MAX]);
    difference_matches(&[0,0,1],&[1,u32::MAX],&[u32::MAX]);
    // 被减数β⁴超出u128，准确差β⁴−1仍由手列四个MAX独立覆盖。
    difference_matches(&[0,0,0,0,1],&[1],&[u32::MAX;4]);
    difference_matches(&[3,0,0,0,2],&[1,0,0,0,1],&[2,0,0,0,1]);
}

#[test]
fn read_only_input_alias_and_empty_zero_keep_unwritten_tail() {
    let backing=[u32::MAX,1];
    let natural=natural_from_canonical_limbs(&backing,CancellationToken::empty()).unwrap();
    let capacity=natural_sub_capacity(&natural).unwrap();let mut output=[0xa5a5_a5a5;4];
    let result=sub_natural(&natural,&natural,&mut output,&capacity,CancellationToken::empty()).unwrap();
    assert!(result.limbs().is_empty());assert_eq!(backing,[u32::MAX,1]);
    assert_eq!(output,[0,0,0xa5a5_a5a5,0xa5a5_a5a5]);
    let zero=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();
    let capacity=natural_sub_capacity(&zero).unwrap();assert_eq!(capacity.max_bits(),1);assert_eq!(capacity.limb_capacity(),1);
    let mut dirty=[99;2];let result=sub_natural(&zero,&zero,&mut dirty,&capacity,CancellationToken::empty()).unwrap();
    assert!(result.limbs().is_empty());assert_eq!(dirty,[99;2]);
}

#[test]
fn exact_33_bit_plan_and_equal_34_bit_inputs_keep_permission_separate_from_slots() {
    let a=natural_from_canonical_limbs(&[0,1],CancellationToken::empty()).unwrap();
    let zero=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();
    let narrow=NaturalCapacity::for_max_bits(33).unwrap();let broad=NaturalCapacity::for_max_bits(64).unwrap();
    assert_eq!(natural_sub_capacity(&a).unwrap().max_bits(),33);assert_eq!(narrow.limb_capacity(),broad.limb_capacity());
    let mut output=[0xcccc_cccc;2];let result=sub_natural(&a,&zero,&mut output,&narrow,CancellationToken::empty()).unwrap();
    assert_eq!(result.limbs(),&[0,1]);
    let equal=natural_from_canonical_limbs(&[0,2],CancellationToken::empty()).unwrap();
    output=[0xcccc_cccc;2];
    code(sub_natural(&equal,&equal,&mut output,&narrow,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[0xcccc_cccc;2]);
    let result=sub_natural(&equal,&equal,&mut output,&broad,CancellationToken::empty()).unwrap();assert!(result.limbs().is_empty());
    let mut one=[0xdddd_dddd];
    code(sub_natural(&a,&zero,&mut one,&broad,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(one,[0xdddd_dddd]);
}

#[test]
fn entry_cancel_then_capacity_then_negative_difference_are_prewrite_gates() {
    let left=natural_from_canonical_limbs(&[0,1],CancellationToken::empty()).unwrap();
    let right=natural_from_canonical_limbs(&[1,1],CancellationToken::empty()).unwrap();
    let short=NaturalCapacity::for_max_bits(32).unwrap();let full=natural_sub_capacity(&left).unwrap();
    let state=CancellationState::new();state.request_cancel();let mut output=[77;2];
    code(sub_natural(&left,&right,&mut output,&short,state.token()),ErrorCode::Cancelled);assert_eq!(output,[77;2]);
    code(sub_natural(&left,&right,&mut output,&short,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[77;2]);
    code(sub_natural(&left,&right,&mut output,&full,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!(output,[77;2]);
    let zero=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();let zcap=natural_sub_capacity(&zero).unwrap();
    code(sub_natural(&zero,&right,&mut output,&zcap,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!(output,[77;2]);
}
