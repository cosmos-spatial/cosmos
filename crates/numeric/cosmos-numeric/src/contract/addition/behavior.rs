//! 手列位权与容量原子拒绝；不以生产加法生成期望值。

use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{NaturalCapacity,natural_from_canonical_limbs,natural_add_capacity,add_natural};

fn code<T>(result: Result<T>, expected: ErrorCode) {
    match result { Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功") }
}

fn sum_matches(left:&[u32],right:&[u32],expected:&[u32]) {
    let a=natural_from_canonical_limbs(left,CancellationToken::empty()).unwrap();
    let b=natural_from_canonical_limbs(right,CancellationToken::empty()).unwrap();
    let cap=natural_add_capacity(&a,&b).unwrap();
    let mut output=[0xdead_beef_u32;8];
    let result=add_natural(&a,&b,&mut output,&cap,CancellationToken::empty()).unwrap();
    assert_eq!(result.limbs(),expected);
    assert_eq!(result.bit_len(),if expected.is_empty(){1}else{32*(expected.len() as u64-1)+u64::from(32-expected[expected.len()-1].leading_zeros())});
}

#[test]
fn exact_zero_asymmetric_and_cross_word_carries_with_dirty_output() {
    sum_matches(&[],&[],&[]);sum_matches(&[],&[7,1],&[7,1]);sum_matches(&[7,1],&[],&[7,1]);
    sum_matches(&[u32::MAX],&[1],&[0,1]);sum_matches(&[u32::MAX,9],&[2],&[1,10]);
    sum_matches(&[u32::MAX;4],&[1],&[0,0,0,0,1]);
    sum_matches(&[0,0,0,0,1],&[7,0,0,0,2],&[7,0,0,0,3]);
}

#[test]
fn read_only_input_alias_is_allowed_and_tail_is_not_a_value() {
    let backing=[u32::MAX,1];
    let n=natural_from_canonical_limbs(&backing,CancellationToken::empty()).unwrap();
    let cap=natural_add_capacity(&n,&n).unwrap();
    let mut output=[0xa5a5_a5a5;4];
    let result=add_natural(&n,&n,&mut output,&cap,CancellationToken::empty()).unwrap();
    assert_eq!(result.limbs(),&[u32::MAX-1,3]);
    assert_eq!(backing,[u32::MAX,1]);assert_eq!(output[2..],[0xa5a5_a5a5;2]);
    let zero=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();
    let cap=natural_add_capacity(&zero,&zero).unwrap();
    let mut dirty=[99_u32;2];
    let result=add_natural(&zero,&zero,&mut dirty,&cap,CancellationToken::empty()).unwrap();
    assert!(result.limbs().is_empty());assert_eq!(dirty,[99;2]);
}

#[test]
fn mathematical_permission_and_initialized_length_are_separate_prewrite_gates() {
    let a=natural_from_canonical_limbs(&[0,1],CancellationToken::empty()).unwrap();
    let zero=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();
    let short=NaturalCapacity::for_max_bits(33).unwrap();let broad=NaturalCapacity::for_max_bits(64).unwrap();
    assert_eq!(short.limb_capacity(),broad.limb_capacity());
    assert_eq!(natural_add_capacity(&a,&zero).unwrap().max_bits(),34);
    let mut output=[0xcccc_cccc;2];
    code(add_natural(&a,&zero,&mut output,&short,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(output,[0xcccc_cccc;2]);
    let result=add_natural(&a,&zero,&mut output,&broad,CancellationToken::empty()).unwrap();assert_eq!(result.limbs(),&[0,1]);
    let mut one=[0xdddd_dddd];
    code(add_natural(&a,&zero,&mut one,&broad,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(one,[0xdddd_dddd]);
    let max=natural_from_canonical_limbs(&[u32::MAX],CancellationToken::empty()).unwrap();
    let cap32=NaturalCapacity::for_max_bits(32).unwrap();let mut sentinel=[123];
    code(add_natural(&max,&zero,&mut sentinel,&cap32,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(sentinel,[123]);
}

#[test]
fn entry_cancel_precedes_capacity_and_never_writes() {
    let a=natural_from_canonical_limbs(&[u32::MAX],CancellationToken::empty()).unwrap();
    let cap=NaturalCapacity::for_max_bits(1).unwrap();let state=CancellationState::new();state.request_cancel();let mut output=[77];
    code(add_natural(&a,&a,&mut output,&cap,state.token()),ErrorCode::Cancelled);assert_eq!(output,[77]);
}
