//! 独立宽整数与手列边界，不调用生产加减/左移生成expected。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs as natural,natural_mul_capacity,mul_natural,NaturalCapacity};
fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}
fn integer(words:&[u32])->u128 {
    words.iter().enumerate().map(|(i,&w)|u128::from(w)<<(32*i)).sum()
}
#[test]
fn max_products_and_shared_input_match_independent_u128() {
    let one=[u32::MAX];let two=[u32::MAX;2];
    for words in [&one[..],&two[..]] {
        let input=natural(words,CancellationToken::empty()).unwrap();
        let expected=integer(words)*integer(words);
        let capacity=natural_mul_capacity(&input,&input).unwrap();let mut output=[u32::MAX;4];
        let product=mul_natural(&input,&input,&mut output,&capacity,CancellationToken::empty()).unwrap();
        assert_eq!(integer(product.limbs()),expected);
        if words.len()==1 {assert_eq!(product.limbs(),&[1,0xffff_fffe]);}
        else {assert_eq!(product.limbs(),&[1,0,0xffff_fffe,u32::MAX]);}
        assert_eq!(words,if words.len()==1 {&one[..]}else{&two[..]});
    }
}
#[test]
fn exact_bit_permission_zero_and_dirty_work_prefix_keep_unused_tail() {
    let a=natural(&[1],CancellationToken::empty()).unwrap();
    {
        let capacity=natural_mul_capacity(&a,&a).unwrap();assert_eq!(capacity.max_bits(),2);assert_eq!(capacity.limb_capacity(),1);
        let mut output=[u32::MAX];let product=mul_natural(&a,&a,&mut output,&capacity,CancellationToken::empty()).unwrap();assert_eq!(product.limbs(),&[1]);
    }
    {
        let b=natural(&[0x8000_0000],CancellationToken::empty()).unwrap();let capacity=natural_mul_capacity(&a,&b).unwrap();
        assert_eq!(capacity.max_bits(),33);assert_eq!(capacity.limb_capacity(),2);
        let mut output=[u32::MAX;2];let product=mul_natural(&a,&b,&mut output,&capacity,CancellationToken::empty()).unwrap();
        assert_eq!(product.limbs(),&[0x8000_0000]);assert_eq!(output,[0x8000_0000,0]);
    }
    {
        let capacity=NaturalCapacity::for_max_bits(128).unwrap();let mut output=[u32::MAX;5];
        let product=mul_natural(&a,&a,&mut output,&capacity,CancellationToken::empty()).unwrap();assert_eq!(product.limbs(),&[1]);
        assert_eq!(output,[1,0,u32::MAX,u32::MAX,u32::MAX]);
    }
    let zero=natural(&[],CancellationToken::empty()).unwrap();
    for (left,right) in [(&zero,&a),(&a,&zero)] {
        let capacity=natural_mul_capacity(left,right).unwrap();assert_eq!(capacity.max_bits(),1);assert_eq!(capacity.limb_capacity(),1);
        let mut output=[u32::MAX;3];let product=mul_natural(left,right,&mut output,&capacity,CancellationToken::empty()).unwrap();
        assert_eq!(product.limbs(),&[]);assert_eq!(product.bit_len(),1);assert_eq!(output,[u32::MAX;3]);
    }
}
#[test]
fn entry_cancel_and_both_permission_failures_precede_writes() {
    let a=natural(&[1],CancellationToken::empty()).unwrap();let mut output=[0x1234_5678];
    let narrow=NaturalCapacity::for_max_bits(1).unwrap();
    code(mul_natural(&a,&a,&mut output,&narrow,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[0x1234_5678]);
    let full=NaturalCapacity::for_max_bits(64).unwrap();
    code(mul_natural(&a,&a,&mut output,&full,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!(output,[0x1234_5678]);
    let state=CancellationState::new();state.request_cancel();
    code(mul_natural(&a,&a,&mut output,&narrow,state.token()),ErrorCode::Cancelled);assert_eq!(output,[0x1234_5678]);
}
