#![forbid(unsafe_code)]

//! RBF08L 隔离错误模型：只比较分子，遗漏正分母的交叉乘积。
//! 既有自然数工厂与比较按其合同工作，本例不引用尚未存在的有理比较 API。

use cosmos_foundation::CancellationToken;
use cosmos_numeric::{compare_natural, natural_from_canonical_limbs};
use std::cmp::Ordering;
use std::io::{self, Write};

/// 准备或输出异常退出 2，不能作为目标数学行为 RED。
fn setup_error(reason: &str) -> ! {
    let _ = writeln!(io::stderr().lock(), "RBF_RATIONAL_COMPARISON_RED_SETUP_ERROR：{reason}");
    std::process::exit(2);
}

/// 为固定输入 2/3、3/5 建立四个真实规范自然数，并独立求有界 i128 交叉关系。
///
/// 四个工厂只借当前栈内只读 backing，空 token 不请求取消；正分母和互素关系
/// 在固定输入检查中成立。交叉乘法由有界 i128 的受检操作完成，不调用数值乘法。
/// 错误模型仅以真实 compare_natural 比较两个分子，故 Less 区别于参考 Greater。
/// 时间及数值局部空间为 O(1)，不申请生产存储，不写 backing；各借用活到末次使用。
/// 一次完整 READY 写出并刷新后，唯一目标断言展示遗漏交叉分母的数学差异。
fn main() {
    let left_numerator = 2_i128;
    let left_denominator = 3_i128;
    let right_numerator = 3_i128;
    let right_denominator = 5_i128;
    let left_num_backing = [2_u32];
    let left_den_backing = [3_u32];
    let right_num_backing = [3_u32];
    let right_den_backing = [5_u32];
    if (left_numerator, left_denominator, right_numerator, right_denominator) != (2, 3, 3, 5)
        || left_num_backing != [2] || left_den_backing != [3]
        || right_num_backing != [3] || right_den_backing != [5]
        || left_denominator <= 0 || right_denominator <= 0
    {
        setup_error("固定有理输入、规范幅值或正分母不符");
    }
    let left_num = match natural_from_canonical_limbs(&left_num_backing, CancellationToken::empty()) {
        Ok(value) => value,
        Err(_) => setup_error("左分子自然数工厂失败"),
    };
    let left_den = match natural_from_canonical_limbs(&left_den_backing, CancellationToken::empty()) {
        Ok(value) => value,
        Err(_) => setup_error("左分母自然数工厂失败"),
    };
    let right_num = match natural_from_canonical_limbs(&right_num_backing, CancellationToken::empty()) {
        Ok(value) => value,
        Err(_) => setup_error("右分子自然数工厂失败"),
    };
    let right_den = match natural_from_canonical_limbs(&right_den_backing, CancellationToken::empty()) {
        Ok(value) => value,
        Err(_) => setup_error("右分母自然数工厂失败"),
    };
    if left_num.limbs() != [2] || left_num.bit_len() != 2
        || left_den.limbs() != [3] || left_den.bit_len() != 2
        || right_num.limbs() != [3] || right_num.bit_len() != 2
        || right_den.limbs() != [5] || right_den.bit_len() != 3
    {
        setup_error("四个真实工厂的规范幅值或位长不符");
    }

    let left_cross = match left_numerator.checked_mul(right_denominator) {
        Some(value) => value,
        None => setup_error("独立 i128 左交叉积溢出"),
    };
    let right_cross = match right_numerator.checked_mul(left_denominator) {
        Some(value) => value,
        None => setup_error("独立 i128 右交叉积溢出"),
    };
    let difference = match left_cross.checked_sub(right_cross) {
        Some(value) => value,
        None => setup_error("独立 i128 交叉差溢出"),
    };
    let denominator_product = match left_denominator.checked_mul(right_denominator) {
        Some(value) => value,
        None => setup_error("独立 i128 分母积溢出"),
    };
    let reference = left_cross.cmp(&right_cross);
    if left_cross != 10 || right_cross != 9 || difference != 1
        || denominator_product != 15 || reference != Ordering::Greater
    {
        setup_error("独立 i128 参考未得到 2/3−3/5=1/15>0");
    }

    // 错误组合模型有意遗漏分母；真实自然数比较本身没有缺陷。
    let wrong = match compare_natural(&left_num, &right_num, CancellationToken::empty()) {
        Ok(order) => order,
        Err(_) => setup_error("真实自然数分子比较失败"),
    };
    if wrong != Ordering::Less || wrong == reference {
        setup_error("错误模型未得到准确 Less 或未区别于独立参考");
    }

    let mut stdout = io::stdout().lock();
    let ready = writeln!(
        stdout,
        "RBF_RATIONAL_COMPARISON_RED_READY left={left_numerator}/{left_denominator} right={right_numerator}/{right_denominator} left_cross={left_cross} right_cross={right_cross} difference={difference}/{denominator_product} wrong={wrong:?} expected={reference:?}"
    )
    .and_then(|()| stdout.flush());
    if ready.is_err() {
        setup_error("READY 写出或刷新失败");
    }
    drop(stdout);

    assert_eq!(
        wrong,
        reference,
        "RBF_RATIONAL_COMPARISON_RED_TARGET_MISSING_CROSS：只比分子的 Less 与独立交叉等式的 Greater 不符"
    );
}
