//! 真实规范化集成、独立有理见证、大值及完整写前不变量。
use crate::{IntegerSign,RationalRef,NaturalCapacity,SquareClassification,natural_from_canonical_limbs,
    integer_from_parts,rational_normalization_capacity,normalize_rational,rational_square_capacity,classify_rational_square};
use cosmos_foundation::{CancellationToken,CancellationState,ErrorCode,Result};
/// 固定测试准备只返回真实规范化输出借用；临时Vec在被测分类宿主之前释放。
/// n/d为输入字数，沿规范化O(max(n,d)^3)时间/O(max(n,d))暂存，无共享写。
/// retained须由调用方在借出qn/qd之前取得；本函数不生成任意pair资格。
pub(super) fn normalized<'n,'d>(n:&[u32],ns:IntegerSign,d:&[u32],ds:IntegerSign,qn:&'n mut[u32],qd:&'d mut[u32])->RationalRef<'n,'d> {
    let token=CancellationToken::empty();
    let numerator=integer_from_parts(ns,natural_from_canonical_limbs(n,token).unwrap(),token).unwrap();
    let denominator=integer_from_parts(ds,natural_from_canonical_limbs(d,token).unwrap(),token).unwrap();
    let (nc,dc,gc,sc)=rational_normalization_capacity(&numerator,&denominator).unwrap();
    let mut g=std::vec![u32::MAX;gc.limb_capacity()];let mut x=std::vec![u32::MAX;sc.limb_capacity()];
    let mut y=std::vec![u32::MAX;sc.limb_capacity()];let mut z=std::vec![u32::MAX;sc.limb_capacity()];
    normalize_rational(&numerator,&denominator,qn,qd,&mut g,&mut x,&mut y,&mut z,&nc,&dc,&gc,&sc,token).unwrap()
}
pub(super) fn is_square(r:Result<SquareClassification>)->bool {
    match r.unwrap_or_else(|_|panic!("分类不应失败")) {SquareClassification::Square=>true,SquareClassification::NonSquare=>false}
}
pub(super) fn error<T>(r:Result<T>,code:ErrorCode) {
    match r {Err(e)=>{assert_eq!(e.code,code);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("应返回指定原错")}
}
fn independent(n:i32,d:i32)->bool {
    if n<0 {return false;}
    (0_i128..=16).any(|a|(1_i128..=16).any(|b|a*a*i128::from(d)==i128::from(n)*b*b))
}
#[test]
fn real_normalized_small_values_match_bounded_rational_witness() {
    for (n,d) in [(2_i32,8_i32),(4,9),(2,9),(4,3),(-4,9),(0,-7),(1,1)] {
        let nb=[n.unsigned_abs()];let db=[d.unsigned_abs()];let mut qn=[u32::MAX;2];let mut qd=[u32::MAX;2];
        let ns=if n<0 {IntegerSign::Negative}else if n==0 {IntegerSign::Zero}else{IntegerSign::Positive};
        let ds=if d<0 {IntegerSign::Negative}else{IntegerSign::Positive};
        let input=normalized(if n==0 {&[]}else{&nb},ns,&db,ds,&mut qn,&mut qd);
        let (s,r,c)=rational_square_capacity(&input).unwrap();
        let mut so=std::vec![91;s.limb_capacity()+1];let mut ro=std::vec![92;r.limb_capacity()+1];let mut co=std::vec![93;c.limb_capacity()+1];
        let expected=if n==0 {true}else{independent(n,d)};
        assert_eq!(is_square(classify_rational_square(&input,&mut so,&mut ro,&mut co,&s,&r,&c,CancellationToken::empty())),expected);
        assert_eq!((so[s.limb_capacity()],ro[r.limb_capacity()],co[c.limb_capacity()]),(91,92,93));
        if n<=0 {assert!(so.iter().all(|v|*v==91));assert!(ro.iter().all(|v|*v==92));assert!(co.iter().all(|v|*v==93));}
        if n==2 && d==8 {assert_eq!(input.numerator().magnitude().limbs(),&[1]);assert_eq!(input.denominator().limbs(),&[4]);}
        if n==0 {assert_eq!((s.max_bits(),r.max_bits(),c.max_bits()),(1,3,2));assert_eq!(input.denominator().limbs(),&[1]);}
        assert_eq!(nb,[n.unsigned_abs()]);assert_eq!(db,[d.unsigned_abs()]);
    }
}
#[test]
fn exact_large_values_reuse_same_three_slots_in_both_orders() {
    let power=[0,0,0,0,0,1];let adjacent=[1,0,0,0,0,1];
    for (n,d,expected) in [(&power[..],&[9][..],true),(&[9][..],&power[..],true),(&adjacent[..],&[9][..],false)] {
        let mut qn=[u32::MAX;6];let mut qd=[u32::MAX;6];
        let input=normalized(n,IntegerSign::Positive,d,IntegerSign::Positive,&mut qn,&mut qd);
        let (s,r,c)=rational_square_capacity(&input).unwrap();
        let mut so=std::vec![u32::MAX;s.limb_capacity()];let mut ro=std::vec![u32::MAX;r.limb_capacity()];let mut co=std::vec![u32::MAX;c.limb_capacity()];
        assert_eq!(is_square(classify_rational_square(&input,&mut so,&mut ro,&mut co,&s,&r,&c,CancellationToken::empty())),expected);
        assert_eq!(input.numerator().magnitude().limbs(),n);assert_eq!(input.denominator().limbs(),d);
    }
    // 2^160=(2^80)^2，且2^160<2^160+1<(2^80+1)^2；未转成u128。
    assert_eq!(power,[0,0,0,0,0,1]);assert_eq!(adjacent,[1,0,0,0,0,1]);
}
#[test]
fn six_short_capacities_include_zero_bits_and_negative_full_initialization() {
    for case in 0..6 {
        let mut qn=[0];let mut qd=[0];
        let (n,sign,d)=if case==1 {(&[][..],IntegerSign::Zero,&[1][..])}
            else if case==3 {(&[4][..],IntegerSign::Negative,&[9][..])}
            else {(&[4][..],IntegerSign::Positive,&[9][..])};
        let input=normalized(n,sign,d,IntegerSign::Positive,&mut qn,&mut qd);
        let (s,r,c)=rational_square_capacity(&input).unwrap();
        let short_s=NaturalCapacity::for_max_bits(if case==0 {s.max_bits()-1}else{s.max_bits()}).unwrap();
        let short_r=NaturalCapacity::for_max_bits(if case==1 {r.max_bits()-1}else{r.max_bits()}).unwrap();
        let short_c=NaturalCapacity::for_max_bits(if case==2 {c.max_bits()-1}else{c.max_bits()}).unwrap();
        let large=NaturalCapacity::for_max_bits(33).unwrap();
        let (sc,rc,cc)=match case {0=>(&short_s,&r,&c),1=>(&s,&short_r,&c),2=>(&s,&r,&short_c),
            3=>(&large,&r,&c),4=>(&s,&large,&c),5=>(&s,&r,&large),_=>unreachable!()};
        let mut so=[91];let mut ro=[92];let mut co=[93];
        error(classify_rational_square(&input,&mut so,&mut ro,&mut co,sc,rc,cc,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
        assert_eq!((so,ro,co),([91],[92],[93]));
        if case==1 {assert_eq!(rc.max_bits(),2);}if case==3 {assert_eq!((sc.max_bits(),sc.limb_capacity()),(33,2));}
    }
}
#[test]
fn precancel_errors_propagate_and_scalar_borrows_nothing() {
    for (n,sign) in [(&[4][..],IntegerSign::Positive),(&[][..],IntegerSign::Zero),(&[4][..],IntegerSign::Negative)] {
        let mut qn=[0];let mut qd=[0];let input=normalized(n,sign,&[9],IntegerSign::Positive,&mut qn,&mut qd);
        let (s,r,c)=rational_square_capacity(&input).unwrap();let mut so=[91];let mut ro=[92];let mut co=[93];
        let state=CancellationState::new();state.request_cancel();
        error(classify_rational_square(&input,&mut so,&mut ro,&mut co,&s,&r,&c,state.token()),ErrorCode::Cancelled);
        assert_eq!((so,ro,co),([91],[92],[93]));
        error(crate::rational_square::classify_natural_square(input.denominator(),&mut so,&mut ro,&mut co,&s,&r,&c,state.token()),ErrorCode::Cancelled);
    }
    let scalar={
        let mut qn=[0];let mut qd=[0];let input=normalized(&[4],IntegerSign::Positive,&[9],IntegerSign::Positive,&mut qn,&mut qd);
        let (s,r,c)=rational_square_capacity(&input).unwrap();let state=CancellationState::new();let mut so=[0];let mut ro=[0];let mut co=[0];
        let result=classify_rational_square(&input,&mut so,&mut ro,&mut co,&s,&r,&c,state.token()).unwrap();
        so.fill(41);ro.fill(42);co.fill(43);assert_eq!((so,ro,co),([41],[42],[43]));result
    };
    assert!(is_square(Ok(scalar)));
}
