//! 定理 J 的跨二次域三向比较；只物化有理中间量。
use core::cmp::Ordering;
use crate::{QuadraticRef, QuadraticWorkspace, QuadraticComparisonCapacity, IntegerSign, RadicalRef,
    sub_rational, add_rational, mul_rational, common::observe,
    quadratic_workspace::{check_input, check_storage, reborrow},
    single_radical::{single_radical_sign, sign_order}};
use cosmos_foundation::{CancellationToken, Result};

mod interval;
mod short;

/// 精确比较受检二次标量；允许有理混合、不同域、正负根及精确相等。
/// L 覆盖全部输入有理分量；九有理槽与八自然数槽完整初始化、互斥且不交输入。
/// 先取消、再逐分量位许可及全部片长预检；错误原传，不交付排序；输入不变。
/// 成功结果不借任何槽，工作区可立即复用；运行错误后槽可脏，结束路径后重新调用。
/// 定理 J 固定次有理运算；最坏时间 O(L³)、工作 O(L) 位、控制 O(1)，无近似细化。
/// 不分配、unsafe、隐式线程或第三方依赖；同一工作区须独占，取消沿原语传播。
pub fn compare_quadratic(
    left: &QuadraticRef<'_, '_, '_>, right: &QuadraticRef<'_, '_, '_>,
    workspace: QuadraticWorkspace<'_>, capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    compare_radical(left.into(), right.into(), workspace, capacity, cancel)
}

/// 比较有理数或带正根内数的实根式。允许有理平方，并识别其与有理输入的相等。
/// 复用定理 J 的符号判定与同号平方比较，两步只要求根内数为正。
/// 工作区、位长许可、取消和失败合同同 `compare_quadratic`，不申请存储。
pub fn compare_radical(
    left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>,
    workspace: QuadraticWorkspace<'_>, capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    compare_impl::<false>(left, right, workspace, capacity, cancel)
}

/// 通过整数闭包络加速精确根式比较。分量、存储、取消及精确相等合同同 `compare_radical`。
/// 短同向比较失败后，只用严格分离的整数闭包络早返；否则执行原定理 J。
#[inline]
pub fn compare_bound_radical(
    left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>,
    workspace: QuadraticWorkspace<'_>, capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    compare_impl::<true>(left, right, workspace, capacity, cancel)
}

/// 闭盒整数包络的额外固定对象与完整根式算术的固定对象顺序复用。
pub const fn bound_radical_interval_control_bytes() -> usize { interval::control_bytes() }

fn compare_impl<const BOUND: bool>(
    left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>,
    workspace: QuadraticWorkspace<'_>, capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe(cancel)?;
    check_input(left.center(), capacity)?;
    check_input(right.center(), capacity)?;
    if let Some(b) = left.radicand() { check_input(b, capacity)?; }
    if let Some(d) = right.radicand() { check_input(d, capacity)?; }
    check_storage(&workspace, capacity)?;
    if let Some(order) = short::agreeing_order(left, right) {
        observe(cancel)?;
        return Ok(order);
    }
    if BOUND && let Some(order) = interval::separated(left, right) {
        observe(cancel)?; // 与短快路相同的早返取消点。
        return Ok(order);
    }
    let QuadraticWorkspace { comparisons: [c0, c1, c2, c3, c4, c5, c6, mut c7, mut c8], mut arithmetic } = workspace;
    let operation = &capacity.operation;
    // 各四则调用以实际输入逐步核 M/W 数学许可，不能借机器字取整余量绕过。
    let p = sub_rational(left.center(), right.center(), c0.numerator, c0.denominator,
        reborrow(&mut arithmetic), operation, cancel)?;
    let su = single_radical_sign(&p, left.sign(), left.radicand(), &mut c7, &mut c8,
        &mut arithmetic, operation, cancel)?;
    let sv = sign_order(right.sign());
    if su == Ordering::Equal { return Ok(sv.reverse()); }
    if sv == Ordering::Equal || su != sv { return Ok(su); }
    // 仅同号才平方；负 gamma 必须在最终恢复符号时反序。
    let gamma = su;
    let p2 = mul_rational(&p, &p, c1.numerator, c1.denominator,
        reborrow(&mut arithmetic), operation, cancel)?;
    let d = match right.radicand() {
        Some(d) => d,
        // 受控有理形式的 sv 为零，已在上方返回。
        None => return Err(cosmos_foundation::Error::new(cosmos_foundation::ErrorCode::InternalInvariantViolation)),
    };
    let v = match left.radicand() {
        Some(b) => {
            // 保持规范批准的结合顺序：(p²+b)−d，不能换为 p²+(b−d)。
            let sum = add_rational(&p2, b, c2.numerator, c2.denominator,
                reborrow(&mut arithmetic), operation, cancel)?;
            sub_rational(&sum, d, c3.numerator, c3.denominator,
                reborrow(&mut arithmetic), operation, cancel)?
        }
        None => sub_rational(&p2, d, c3.numerator, c3.denominator,
            reborrow(&mut arithmetic), operation, cancel)?,
    };
    let v_sign = if let Some(b) = left.radicand() {
        // 乘常数 2 的分母为 1；不能用 p+p 的通分膨胀替代 2p。
        let two = normalized_two(&mut c7, &mut arithmetic, cancel)?;
        let twice_p = mul_rational(&p, &two, c4.numerator, c4.denominator,
            reborrow(&mut arithmetic), operation, cancel)?;
        let w_sign = match left.sign() {
            IntegerSign::Positive => twice_p.numerator().sign(),
            IntegerSign::Negative => crate::rational_sum::negate(twice_p.numerator().sign()),
            IntegerSign::Zero => IntegerSign::Zero,
        };
        if matches!(w_sign, IntegerSign::Zero) { sign_order(v.numerator().sign()) }
        else {
            // ε²=1，w²=(2p)²；只需保留 w 的独立符号，无须再构造一次有理数。
            let w2 = mul_rational(&twice_p, &twice_p, c5.numerator, c5.denominator,
                reborrow(&mut arithmetic), operation, cancel)?;
            let r = mul_rational(&w2, b, c6.numerator, c6.denominator,
                reborrow(&mut arithmetic), operation, cancel)?;
            single_radical_sign(&v, w_sign, Some(&r), &mut c7, &mut c8,
                &mut arithmetic, operation, cancel)?
        }
    } else { sign_order(v.numerator().sign()) };
    Ok(if gamma == Ordering::Less { v_sign.reverse() } else { v_sign })
}

/// 2/1 仍沿已有完整规范化形成资格；C7 的临时借用在下一次符号核前结束。
/// 固定整数只读，不申请存储；R4～R7 与输出分离，沿既有取消和数学许可检查。
fn normalized_two<'s>(
    output: &'s mut crate::RationalSlot<'_>, arithmetic: &mut crate::RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<crate::RationalRef<'s, 's>> {
    let numerator = crate::integer_from_parts(IntegerSign::Positive,
        crate::natural_from_canonical_limbs(&[2], cancel)?, cancel)?;
    let denominator = crate::integer_from_parts(IntegerSign::Positive,
        crate::natural_from_canonical_limbs(&[1], cancel)?, cancel)?;
    let (nc, dc, gc, sc) = crate::rational_normalization_capacity(&numerator, &denominator)?;
    crate::normalize_rational(&numerator, &denominator, &mut *output.numerator, &mut *output.denominator,
        &mut *arithmetic.r4, &mut *arithmetic.r5, &mut *arithmetic.r6, &mut *arithmetic.r7,
        &nc, &dc, &gc, &sc, cancel)
}
