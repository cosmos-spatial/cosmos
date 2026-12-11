//! 独立u128商余与容量/双输出行为；不调用新算法生成expected。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs as natural,natural_div_rem_capacity,div_rem_natural,NaturalCapacity};
fn code<T>(result:Result<T>,expected:ErrorCode) {match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}}
fn words(mut value:u128)->std::vec::Vec<u32> {let mut out=std::vec::Vec::new();while value!=0 {out.push(value as u32);value>>=32;}out}
fn integer(words:&[u32])->u128 {words.iter().enumerate().map(|(i,&w)|u128::from(w)<<(32*i)).sum()}
#[test]
fn finite_native_u128_oracle_covers_zero_multilimb_and_remainder_width() {
    let beta=1_u128<<32;
    for (u,d) in [(0,1),(1,2),(17,17),(29,15),(beta,1),(beta+1,1),(2*beta-3,beta-1),(beta*beta,beta+1),(u128::MAX,beta+1),(u128::MAX,u128::MAX),(u128::MAX,1),(1,u128::MAX),(u128::MAX-1,(1_u128<<96)+3)] {
        let uw=words(u);let dw=words(d);let nu=natural(&uw,CancellationToken::empty()).unwrap();let nd=natural(&dw,CancellationToken::empty()).unwrap();
        let (qc,rc)=natural_div_rem_capacity(&nu,&nd).unwrap();let mut q=std::vec![u32::MAX;qc.limb_capacity()+1];let mut r=std::vec![u32::MAX;rc.limb_capacity()+1];
        let (qv,rv)=div_rem_natural(&nu,&nd,&mut q,&mut r,&qc,&rc,CancellationToken::empty()).unwrap();
        let qn=integer(qv.limbs());let rn=integer(rv.limbs());assert_eq!((qn,rn),(u/d,u%d));assert_eq!(qn*d+rn,u);assert!(rn<d);
        assert_eq!(q[qc.limb_capacity()],u32::MAX);assert_eq!(r[rc.limb_capacity()],u32::MAX);assert_eq!((integer(&uw),integer(&dw)),(u,d));
    }
}
#[test]
fn zero_is_two_empty_values_shared_input_and_dirty_extra_capacity() {
    let zero=natural(&[],CancellationToken::empty()).unwrap();let d=natural(&[u32::MAX],CancellationToken::empty()).unwrap();let (qc,rc)=natural_div_rem_capacity(&zero,&d).unwrap();assert_eq!((qc.max_bits(),rc.max_bits()),(1,1));
    let mut q=[u32::MAX;2];let mut r=[u32::MAX;2];let (qv,rv)=div_rem_natural(&zero,&d,&mut q,&mut r,&qc,&rc,CancellationToken::empty()).unwrap();assert_eq!((qv.limbs(),rv.limbs()),(&[][..],&[][..]));assert_eq!((qv.bit_len(),rv.bit_len()),(1,1));assert_eq!((q,r),([u32::MAX;2],[u32::MAX;2]));
    let cap=NaturalCapacity::for_max_bits(128).unwrap();let mut q=[u32::MAX;5];let mut r=[u32::MAX;5];let (qv,rv)=div_rem_natural(&d,&d,&mut q,&mut r,&cap,&cap,CancellationToken::empty()).unwrap();assert_eq!(qv.limbs(),&[1]);assert!(rv.limbs().is_empty());
    assert_eq!(q,[1,u32::MAX,u32::MAX,u32::MAX,u32::MAX]);assert_eq!(r,[0,0,u32::MAX,u32::MAX,u32::MAX]);
}
#[test]
fn permission_full_capacity_zero_divisor_and_entry_cancel_precede_all_writes() {
    let u=natural(&[29],CancellationToken::empty()).unwrap();let d=natural(&[15],CancellationToken::empty()).unwrap();let zero=natural(&[],CancellationToken::empty()).unwrap();let (qc,rc)=natural_div_rem_capacity(&u,&d).unwrap();assert_eq!((qc.max_bits(),rc.max_bits()),(5,5));
    let narrow=NaturalCapacity::for_max_bits(4).unwrap();let full=NaturalCapacity::for_max_bits(64).unwrap();
    for (qcap,rcap) in [(&narrow,&rc),(&qc,&narrow),(&full,&rc),(&qc,&full)] {let mut q=[7];let mut r=[9];code(div_rem_natural(&u,&d,&mut q,&mut r,qcap,rcap,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!((q,r),([7],[9]));}
    code(natural_div_rem_capacity(&zero,&zero),ErrorCode::InternalInvariantViolation);
    let mut q=[7];let mut r=[9];code(div_rem_natural(&zero,&zero,&mut q,&mut r,&qc,&rc,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!((q,r),([7],[9]));
    let state=CancellationState::new();state.request_cancel();code(div_rem_natural(&zero,&zero,&mut q,&mut r,&narrow,&narrow,state.token()),ErrorCode::Cancelled);assert_eq!((q,r),([7],[9]));
}
