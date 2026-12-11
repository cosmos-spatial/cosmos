//! 真实256字步骤、完成取消及必要私有前件拒绝。

use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs,natural_shl_capacity,shl_natural,shl_step::shl_step,shl_finish::finish_shl};

fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}

#[test]
fn zero_prefix_and_source_each_count_toward_256_and_cancel_without_progress() {
    {
        let input=[1];let state=CancellationState::new();let mut output=[99;258];let(mut next,mut carry,mut used)=(0,0,0);
        assert_eq!(shl_step(&input,&mut output,257,0,258,&mut next,&mut carry,&mut used,state.token()),Ok(false));
        assert_eq!((next,carry,used),(256,0,0));assert!(output[..256].iter().all(|&x|x==0));state.request_cancel();
        code(shl_step(&input,&mut output,257,0,258,&mut next,&mut carry,&mut used,state.token()),ErrorCode::Cancelled);
        assert_eq!((next,carry,used),(256,0,0));assert_eq!(&output[256..],&[99,99]);
        let value=natural_from_canonical_limbs(&input,CancellationToken::empty()).unwrap();let capacity=natural_shl_capacity(&value,257*32).unwrap();let mut fresh=[99;258];
        let result=shl_natural(&value,257*32,&mut fresh,&capacity,CancellationToken::empty()).unwrap();assert_eq!(result.limbs().len(),258);assert_eq!(result.bit_len(),8225);
        assert!(fresh[..257].iter().all(|&x|x==0));assert_eq!(fresh[257],1);
    }
    {
        let input=[u32::MAX;257];let state=CancellationState::new();let mut output=[99;258];let(mut next,mut carry,mut used)=(0,0,0);
        assert_eq!(shl_step(&input,&mut output,0,1,257,&mut next,&mut carry,&mut used,state.token()),Ok(false));
        assert_eq!((next,carry,used),(256,1,256));state.request_cancel();
        code(shl_step(&input,&mut output,0,1,257,&mut next,&mut carry,&mut used,state.token()),ErrorCode::Cancelled);
        assert_eq!((next,carry,used),(256,1,256));assert_eq!(&output[256..],&[99,99]);
        let value=natural_from_canonical_limbs(&input,CancellationToken::empty()).unwrap();let capacity=natural_shl_capacity(&value,1).unwrap();let mut fresh=[99;258];
        let result=shl_natural(&value,1,&mut fresh,&capacity,CancellationToken::empty()).unwrap();assert_eq!(result.limbs().len(),258);assert_eq!(result.bit_len(),8225);
        assert_eq!(fresh[0],0xffff_fffe);assert!(fresh[1..257].iter().all(|&x|x==u32::MAX));assert_eq!(fresh[257],1);assert_eq!(input,[u32::MAX;257]);
    }
}

#[test]
fn multibit_tail_may_be_written_but_cancelled_factory_never_issues_a_value() {
    let state=CancellationState::new();let mut output=[99;2];let(mut next,mut carry,mut used)=(0,0,0);
    assert_eq!(shl_step(&[u32::MAX],&mut output,0,31,1,&mut next,&mut carry,&mut used,state.token()),Ok(true));
    assert_eq!((next,carry,used),(1,0x7fff_ffff,1));state.request_cancel();
    code(finish_shl(&mut output,1,31,carry,used,63,state.token()),ErrorCode::Cancelled);assert_eq!(output,[0x8000_0000,0x7fff_ffff]);
}

#[test]
fn invalid_residual_or_carry_is_iiv_before_shift_and_before_late_cancel() {
    let mut output=[7;2];let(mut next,mut carry,mut used)=(0,0,0);
    code(shl_step(&[1],&mut output,0,32,1,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    carry=2;code(shl_step(&[1],&mut output,0,1,1,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    assert_eq!((next,carry,used),(0,2,0));assert_eq!(output,[7;2]);
    let state=CancellationState::new();state.request_cancel();
    code(finish_shl(&mut output,1,32,0,1,32,state.token()),ErrorCode::InternalInvariantViolation);
    code(finish_shl(&mut output,1,1,2,1,32,state.token()),ErrorCode::InternalInvariantViolation);
    code(finish_shl(&mut output,1,0,0,2,32,state.token()),ErrorCode::InternalInvariantViolation);assert_eq!(output,[7;2]);
}
