//! 独立原生u128 Euclid与字面oracle；覆盖零、次序、共同因子和跨字。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs as natural,natural_gcd_capacity,gcd_natural,NaturalCapacity};
fn code<T>(r:Result<T>,c:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
fn reference(mut a:u128,mut b:u128)->u128 {while b!=0 {let r=a%b;a=b;b=r;}a}
fn words(mut value:u128)->std::vec::Vec<u32> {let mut result=std::vec::Vec::new();while value!=0 {result.push(value as u32);value>>=32;}result}
fn exact(a:u128,b:u128,literal:u128) {
    let left=words(a);let right=words(b);let t=CancellationToken::empty();let l=natural(&left,t).unwrap();let r=natural(&right,t).unwrap();
    let (gc,sc)=natural_gcd_capacity(&l,&r).unwrap();let mut g=std::vec![u32::MAX;gc.limb_capacity()];let mut x=std::vec![u32::MAX;sc.limb_capacity()];let mut y=x.clone();let mut z=x.clone();
    let result=gcd_natural(&l,&r,&mut g,&mut x,&mut y,&mut z,&gc,&sc,t).unwrap();
    assert_eq!(reference(a,b),literal);assert_eq!(result.limbs(),words(literal));assert_eq!((left,right),(words(a),words(b)));
}
#[test]
fn zero_orders_common_factors_fibonacci_and_u128_oracle_are_exact() {
    for (a,b,g) in [(0,0,0),(48,0,48),(0,48,48),(48,18,6),(18,48,6),(48,48,48),(0xffff_fffd,0xffff_ffff,1),(120,84,12),(12_200_160_415_121_876_738,7_540_113_804_746_346_429,1),((1_u128<<96)+1,(1_u128<<64)+1,1)] {exact(a,b,g);}
    let a=(1_u128<<127)-1;let b=(1_u128<<93)+17;exact(a,b,reference(a,b));
}
#[test]
fn k_plus_one_permission_and_every_full_capacity_are_checked_before_writes() {
    let t=CancellationToken::empty();let l=natural(&[48],t).unwrap();let r=natural(&[18],t).unwrap();let (gc,sc)=natural_gcd_capacity(&l,&r).unwrap();assert_eq!((gc.max_bits(),sc.max_bits(),gc.limb_capacity(),sc.limb_capacity()),(6,7,1,1));
    let short=NaturalCapacity::for_max_bits(6).unwrap();let mut g=[9];let mut x=[9];let mut y=[9];let mut z=[9];
    code(gcd_natural(&l,&r,&mut g,&mut x,&mut y,&mut z,&gc,&short,t),ErrorCode::InternalInvariantViolation);assert_eq!((g,x,y,z),([9],[9],[9],[9]));
    let too_small=NaturalCapacity::for_max_bits(5).unwrap();code(gcd_natural(&l,&r,&mut g,&mut x,&mut y,&mut z,&too_small,&sc,t),ErrorCode::InternalInvariantViolation);assert_eq!((g,x,y,z),([9],[9],[9],[9]));
    let wide=NaturalCapacity::for_max_bits(65).unwrap();
    for short_region in 0..4 {let mut g=std::vec![9;if short_region==0 {2}else{3}];let mut x=std::vec![9;if short_region==1 {2}else{3}];let mut y=std::vec![9;if short_region==2 {2}else{3}];let mut z=std::vec![9;if short_region==3 {2}else{3}];
        code(gcd_natural(&l,&r,&mut g,&mut x,&mut y,&mut z,&wide,&wide,t),ErrorCode::InternalInvariantViolation);assert!(g.iter().chain(&x).chain(&y).chain(&z).all(|&w|w==9));}
    let l=natural(&[0xffff_fffd],t).unwrap();let r=natural(&[u32::MAX],t).unwrap();let (gc,sc)=natural_gcd_capacity(&l,&r).unwrap();assert_eq!((gc.max_bits(),sc.max_bits(),gc.limb_capacity(),sc.limb_capacity()),(32,33,1,2));
}
#[test]
fn readonly_input_alias_is_valid_and_entry_cancellation_precedes_invalid_output() {
    let t=CancellationToken::empty();let n=natural(&[48],t).unwrap();let (gc,sc)=natural_gcd_capacity(&n,&n).unwrap();let mut g=[0];let mut x=[0];let mut y=[0];let mut z=[0];
    assert_eq!(gcd_natural(&n,&n,&mut g,&mut x,&mut y,&mut z,&gc,&sc,t).unwrap().limbs(),&[48]);
    let state=CancellationState::new();state.request_cancel();let cap=NaturalCapacity::for_max_bits(1).unwrap();let mut g=[9];let mut x=[];let mut y=[];let mut z=[];
    code(gcd_natural(&n,&n,&mut g,&mut x,&mut y,&mut z,&cap,&cap,state.token()),ErrorCode::Cancelled);assert_eq!(g,[9]);
}
