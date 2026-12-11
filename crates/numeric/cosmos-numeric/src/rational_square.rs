//! 规范资格、平方根余量及不带借用分类的组合，不接受原始pair。
use cosmos_foundation::{CancellationToken,Result};
use crate::{NaturalRef,NaturalCapacity,RationalRef,IntegerSign,SquareClassification,sqrt_rem_natural,
    common::observe,rational_square_capacity::check_rational_square_scratch};
/// 对规范非负整数仅以准确余量是否为空作分类，底层Err原传。
/// 三片排他且不交活输入，完整容量由真实sqrt预检；无申请或共享写。
/// N位时间O(N²)、工作O(N)位、额外控制O(1)；根/余量借用结束后仅返回标量。
pub(crate) fn classify_natural_square(input:&NaturalRef<'_>,root:&mut[u32],remainder:&mut[u32],threshold:&mut[u32],
    root_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity,
    cancel:CancellationToken<'_>)->Result<SquareClassification> {
    let root_work=&mut *root;let remainder_work=&mut *remainder;let threshold_work=&mut *threshold;
    let calculated=sqrt_rem_natural(input,root_work,remainder_work,threshold_work,root_capacity,remainder_capacity,threshold_capacity,cancel);
    let values=match calculated {Ok(values)=>values,Err(error)=>return Err(error)};
    let (_root_value,remainder_value)=values;
    let remainder_ref=&remainder_value;let limbs=remainder_ref.limbs();let count=limbs.len();let zero=count==0;
    let classified=if zero {SquareClassification::Square}else{SquareClassification::NonSquare};Ok(classified)
}
/// 对私有规范RationalRef准确判定完全平方：非负互素u/v恰在u、v均平方时成立。
/// 入口先取消，完整三位许可/三初始化预检先于负数、零和任何写入；不足空上下文IIV。
/// 输入只读可别名；S/R/C互斥且不交活输入，无申请、扩容、unsafe或共享可写状态。
/// 第一次助手返回后根/余量借用已结束，第二次复用同槽；所有Err原传，不转换阴性。
/// U/V为分子/分母位数，最坏O(U²+V²)时间、O(max(U,V))工作位和O(1)控制。
/// 分类不借输入、容量、token或工作片；不返回有理根，不追加可能覆盖原错的尾观察。
pub fn classify_rational_square(input:&RationalRef<'_,'_>,root:&mut[u32],remainder:&mut[u32],threshold:&mut[u32],
    root_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity,
    cancel:CancellationToken<'_>)->Result<SquareClassification> {
    let observed=observe(cancel);match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let root_preflight=&*root;let remainder_preflight=&*remainder;let threshold_preflight=&*threshold;
    let checked=check_rational_square_scratch(input,root_preflight,remainder_preflight,threshold_preflight,root_capacity,remainder_capacity,threshold_capacity);
    match checked {Ok(())=>(),Err(error)=>return Err(error)}
    let numerator=input.numerator();let sign=numerator.sign();
    match sign {
        IntegerSign::Negative=>return Ok(SquareClassification::NonSquare),
        IntegerSign::Zero=>return Ok(SquareClassification::Square),
        IntegerSign::Positive=>(),
    }
    let magnitude=numerator.magnitude();let denominator=input.denominator();
    let first_root=&mut *root;let first_remainder=&mut *remainder;let first_threshold=&mut *threshold;
    let first_test=classify_natural_square(magnitude,first_root,first_remainder,first_threshold,root_capacity,remainder_capacity,threshold_capacity,cancel);
    let first_class=match first_test {Ok(classified)=>classified,Err(error)=>return Err(error)};
    match first_class {SquareClassification::NonSquare=>return Ok(SquareClassification::NonSquare),SquareClassification::Square=>()}
    let second_root=&mut *root;let second_remainder=&mut *remainder;let second_threshold=&mut *threshold;
    let second_test=classify_natural_square(denominator,second_root,second_remainder,second_threshold,root_capacity,remainder_capacity,threshold_capacity,cancel);
    second_test
}
