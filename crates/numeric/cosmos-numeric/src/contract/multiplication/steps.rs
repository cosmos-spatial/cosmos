//! 真实清零/二维乘法步、末槽及行尾计费边界。
use cosmos_foundation::{CancellationToken,ErrorCode};
use crate::{mul_clear::clear_mul_step,mul_step::mul_step,mul_finish::finish_mul};
#[test]
fn clear_257_and_258_words_only_writes_each_bounded_work_prefix() {
    for work in [257,258] {
        let mut output=[u32::MAX;259];let mut next=0;
        assert_eq!(clear_mul_step(&mut output,work,&mut next,CancellationToken::empty()),Ok(false));assert_eq!(next,256);
        assert!(output[..256].iter().all(|&x|x==0));assert!(output[256..].iter().all(|&x|x==u32::MAX));
        assert_eq!(clear_mul_step(&mut output,work,&mut next,CancellationToken::empty()),Ok(true));assert_eq!(next,work);
        assert!(output[..work].iter().all(|&x|x==0));assert!(output[work..].iter().all(|&x|x==u32::MAX));
    }
}
#[test]
fn cell_and_tail_each_count_one_unit_across_long_and_short_rows() {
    for m in [256,257] {
        let left=[u32::MAX];let right=[u32::MAX;257];let mut output=[0;258];let(mut row,mut column,mut carry)=(0,0,0);
        assert_eq!(mul_step(&left,&right[..m],&mut output,m+1,&mut row,&mut column,&mut carry,CancellationToken::empty()),Ok(false));
        assert_eq!((row,column,carry),(0,256,0xffff_fffe));assert_eq!(output[0],1);assert!(output[1..256].iter().all(|&x|x==u32::MAX));assert!(output[256..].iter().all(|&x|x==0));
        assert_eq!(mul_step(&left,&right[..m],&mut output,m+1,&mut row,&mut column,&mut carry,CancellationToken::empty()),Ok(true));
        assert_eq!((row,column,carry),(1,0,0));assert_eq!(output[m],0xffff_fffe);
        assert!(output[1..m].iter().all(|&x|x==u32::MAX));
    }
    let left=[u32::MAX;129];let right=[u32::MAX];let mut output=[0;130];let(mut row,mut column,mut carry)=(0,0,0);
    assert_eq!(mul_step(&left,&right,&mut output,130,&mut row,&mut column,&mut carry,CancellationToken::empty()),Ok(false));
    assert_eq!((row,column,carry),(128,0,0));assert_eq!(output[129],0);
    assert_eq!(mul_step(&left,&right,&mut output,130,&mut row,&mut column,&mut carry,CancellationToken::empty()),Ok(true));assert_eq!((row,column,carry),(129,0,0));
}
#[test]
fn absent_top_zero_carry_finishes_and_invalid_progress_is_rejected() {
    let mut output=[0];let(mut row,mut column,mut carry)=(0,0,0);
    assert_eq!(mul_step(&[1],&[1],&mut output,1,&mut row,&mut column,&mut carry,CancellationToken::empty()),Ok(true));assert_eq!((row,column,carry),(1,0,0));
    let value=finish_mul(&mut output,1,1,2,CancellationToken::empty()).unwrap();assert_eq!(value.limbs(),&[1]);
    for initial in [(2,0,0),(0,2,0),(0,0,0x1_0000_0000),(1,1,0),(0,1,1)] {
        let(mut row,mut column,mut carry)=initial;let mut output=[0];
        let error=mul_step(&[1],&[1],&mut output,1,&mut row,&mut column,&mut carry,CancellationToken::empty()).unwrap_err();
        assert_eq!(error.code,ErrorCode::InternalInvariantViolation);assert_eq!((row,column,carry),initial);assert_eq!(output,[0]);
    }
}
