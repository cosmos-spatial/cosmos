//! 准确手列位权、dirty输出与写前拒绝；不以生产左移生成期望。

use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{NaturalCapacity,natural_from_canonical_limbs,natural_shl_capacity,shl_natural};

fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}
fn shifted_matches(input:&[u32],shift:u64,expected:&[u32]) {
    let value=natural_from_canonical_limbs(input,CancellationToken::empty()).unwrap();
    let capacity=natural_shl_capacity(&value,shift).unwrap();let mut output=[0xdead_beef;8];
    let result=shl_natural(&value,shift,&mut output,&capacity,CancellationToken::empty()).unwrap();
    assert_eq!(result.limbs(),expected);
    assert_eq!(result.bit_len(),if expected.is_empty(){1}else{32*(expected.len() as u64-1)+u64::from(32-expected[expected.len()-1].leading_zeros())});
    assert_eq!(input,value.limbs());
}

#[test]
fn zero_arbitrary_shift_and_exact_copy_whole_cross_word_and_multibit_carry() {
    for shift in [0,17,u64::MAX] {shifted_matches(&[],shift,&[]);}
    shifted_matches(&[7,1],0,&[7,1]);shifted_matches(&[7,1],32,&[0,7,1]);
    shifted_matches(&[u32::MAX],1,&[0xffff_fffe,1]);
    shifted_matches(&[u32::MAX],31,&[0x8000_0000,0x7fff_ffff]);
    shifted_matches(&[u32::MAX],33,&[0,0xffff_fffe,1]);
    shifted_matches(&[u32::MAX,u32::MAX],31,&[0x8000_0000,u32::MAX,0x7fff_ffff]);
}

#[test]
fn dirty_zero_prefix_is_written_and_zero_does_not_erase_tail() {
    let value=natural_from_canonical_limbs(&[1],CancellationToken::empty()).unwrap();
    let capacity=natural_shl_capacity(&value,64).unwrap();let mut output=[99;5];
    let result=shl_natural(&value,64,&mut output,&capacity,CancellationToken::empty()).unwrap();
    assert_eq!(result.limbs(),&[0,0,1]);assert_eq!(output,[0,0,1,99,99]);
    let zero=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();
    let capacity=natural_shl_capacity(&zero,u64::MAX).unwrap();assert_eq!(capacity.max_bits(),1);assert_eq!(capacity.limb_capacity(),1);
    let mut output=[77;2];let result=shl_natural(&zero,u64::MAX,&mut output,&capacity,CancellationToken::empty()).unwrap();
    assert!(result.limbs().is_empty());assert_eq!(output,[77;2]);
}

#[test]
fn exact_bit_permission_and_full_initialized_length_are_independent_prewrite_gates() {
    let value=natural_from_canonical_limbs(&[0,1],CancellationToken::empty()).unwrap();
    let narrow=NaturalCapacity::for_max_bits(33).unwrap();let exact=NaturalCapacity::for_max_bits(34).unwrap();let broad=NaturalCapacity::for_max_bits(64).unwrap();
    assert_eq!(narrow.limb_capacity(),broad.limb_capacity());let mut output=[88;2];
    code(shl_natural(&value,1,&mut output,&narrow,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[88;2]);
    for capacity in [&exact,&broad] {let result=shl_natural(&value,1,&mut output,capacity,CancellationToken::empty()).unwrap();assert_eq!(result.limbs(),&[0,2]);}
    let roomy=NaturalCapacity::for_max_bits(96).unwrap();output=[88;2];
    code(shl_natural(&value,1,&mut output,&roomy,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[88;2]);
}

#[test]
fn max_shift_overflow_and_entry_cancellation_are_prewrite_and_huge_plan_never_allocates() {
    let value=natural_from_canonical_limbs(&[1],CancellationToken::empty()).unwrap();let capacity=natural_shl_capacity(&value,0).unwrap();
    let mut output=[77];code(shl_natural(&value,u64::MAX,&mut output,&capacity,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[77]);
    code(natural_shl_capacity(&value,u64::MAX),ErrorCode::RepresentationCapacityExceeded);
    let state=CancellationState::new();state.request_cancel();
    code(shl_natural(&value,u64::MAX,&mut output,&capacity,state.token()),ErrorCode::Cancelled);assert_eq!(output,[77]);
    code(shl_natural(&value,1,&mut [],&capacity,state.token()),ErrorCode::Cancelled);
    let huge=natural_shl_capacity(&value,u64::MAX-1).unwrap();assert_eq!(huge.max_bits(),u64::MAX);
    assert_eq!(huge.limb_capacity() as u128,1_u128<<59);assert_eq!(huge.allocation_layout().allocation_bytes() as u128,1_u128<<61);
}
