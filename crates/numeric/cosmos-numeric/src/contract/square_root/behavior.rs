//! 独立u128数学参考、三位许可、完整初始化容量和dirty尾保持。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{NaturalCapacity,natural_from_canonical_limbs,natural_sqrt_rem_capacity,sqrt_rem_natural,sqrt_rem_capacity::check_sqrt_rem_outputs};
fn code<T>(result:Result<T>,expected:ErrorCode) {match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!((error.stage,error.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
fn limbs(mut n:u128)->std::vec::Vec<u32> {let mut out=std::vec::Vec::new();while n!=0 {out.push(n as u32);n>>=32;}out}
fn number(words:&[u32])->u128 {let mut n=0_u128;for &w in words.iter().rev() {n=(n<<32)|u128::from(w);}n}
/// 独立有界二分搜索，不使用被测二位递推；mid<2^64使平方保持u128精确。
fn oracle(n:u128)->(u128,u128) {let mut lo=0;let mut hi=1_u128<<64;while lo+1<hi {let mid=lo+(hi-lo)/2;if mid*mid<=n {lo=mid;}else{hi=mid;}}(lo,n-lo*lo)}
#[test]
fn independent_integer_search_small_square_and_word_boundaries_keep_dirty_tails() {
    let beta=1_u128<<32;
    for n in [0,1,2,3,4,15,63,(beta-1)*(beta-1),beta*beta-1,beta*beta] {
        let words=limbs(n);let input=natural_from_canonical_limbs(&words,CancellationToken::empty()).unwrap();let (sc,rc,cc)=natural_sqrt_rem_capacity(&input).unwrap();
        let mut s=std::vec![u32::MAX;sc.limb_capacity()+2];let mut r=std::vec![u32::MAX;rc.limb_capacity()+2];let mut c=std::vec![u32::MAX;cc.limb_capacity()+2];
        {let (sv,rv)=sqrt_rem_natural(&input,&mut s,&mut r,&mut c,&sc,&rc,&cc,CancellationToken::empty()).unwrap();let actual=(number(sv.limbs()),number(rv.limbs()));assert_eq!(actual,oracle(n));assert_eq!(actual.0*actual.0+actual.1,n);assert!(actual.1<2*actual.0+1);assert_eq!(actual.1==0,[0,1,4,(beta-1)*(beta-1),beta*beta].contains(&n));}
        assert!(s[sc.limb_capacity()..].iter().all(|&w|w==u32::MAX));assert!(r[rc.limb_capacity()..].iter().all(|&w|w==u32::MAX));assert!(c[cc.limb_capacity()..].iter().all(|&w|w==u32::MAX));assert_eq!(words,limbs(n));
    }
}
#[test]
fn all_math_licenses_and_complete_capacities_precede_any_work_write() {
    let words=[63];let n=natural_from_canonical_limbs(&words,CancellationToken::empty()).unwrap();let (sc,rc,cc)=natural_sqrt_rem_capacity(&n).unwrap();assert_eq!((sc.max_bits(),rc.max_bits(),cc.max_bits()),(3,5,4));
    for index in 0..3 {let short_s=NaturalCapacity::for_max_bits(if index==0 {2}else{3}).unwrap();let short_r=NaturalCapacity::for_max_bits(if index==1 {4}else{5}).unwrap();let short_c=NaturalCapacity::for_max_bits(if index==2 {3}else{4}).unwrap();let mut s=[9];let mut r=[10];let mut c=[11];code(sqrt_rem_natural(&n,&mut s,&mut r,&mut c,&short_s,&short_r,&short_c,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!((s,r,c),([9],[10],[11]));}
    let large=NaturalCapacity::for_max_bits(65).unwrap();
    for index in 0..3 {let mut s=[9;3];let mut r=[10;3];let mut c=[11;3];let sl=if index==0 {2}else{3};let rl=if index==1 {2}else{3};let cl=if index==2 {2}else{3};code(sqrt_rem_natural(&n,&mut s[..sl],&mut r[..rl],&mut c[..cl],&large,&large,&large,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);assert_eq!((s,r,c),([9;3],[10;3],[11;3]));}
    let mut s=[9;3];let mut r=[10;3];let mut c=[11;3];let limits=check_sqrt_rem_outputs(&n,&s,&r,&c,&large,&large,&large).unwrap();assert_eq!(limits,(3,4,1,1,1));
    {let (sv,rv)=sqrt_rem_natural(&n,&mut s,&mut r,&mut c,&large,&large,&large,CancellationToken::empty()).unwrap();assert_eq!((sv.limbs(),rv.limbs()),(&[7][..],&[14][..]));}
    assert_eq!((s[1..].to_vec(),r[1..].to_vec(),c[1..].to_vec()),(std::vec![9;2],std::vec![10;2],std::vec![11;2]));
}
#[test]
fn zero_has_complete_one_word_licenses_zero_work_and_entry_cancellation_priority() {
    let n=natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();let (sc,rc,cc)=natural_sqrt_rem_capacity(&n).unwrap();assert_eq!((sc.max_bits(),rc.max_bits(),cc.max_bits()),(1,1,1));
    let mut s=[9];let mut r=[10];let mut c=[11];assert_eq!(check_sqrt_rem_outputs(&n,&s,&r,&c,&sc,&rc,&cc).unwrap(),(1,1,0,0,0));
    {let (sv,rv)=sqrt_rem_natural(&n,&mut s,&mut r,&mut c,&sc,&rc,&cc,CancellationToken::empty()).unwrap();assert!(sv.limbs().is_empty());assert!(rv.limbs().is_empty());}assert_eq!((s,r,c),([9],[10],[11]));
    code(sqrt_rem_natural(&n,&mut [],&mut r,&mut c,&sc,&rc,&cc,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    let state=CancellationState::new();state.request_cancel();code(sqrt_rem_natural(&n,&mut [],&mut r,&mut c,&sc,&rc,&cc,state.token()),ErrorCode::Cancelled);assert_eq!((s,r,c),([9],[10],[11]));
}
