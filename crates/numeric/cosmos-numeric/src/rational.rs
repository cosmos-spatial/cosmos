//! 有理规范形的完整规范化与已检查不可变拥有值的受控重借路径。
mod owning;
pub(crate) mod accumulator;
pub(crate) mod field_cell;
pub(crate) mod word_arithmetic;
pub use owning::{Rational, PreparedRational, prepare_rational_result, rational_owning_control_cost};
pub use owning::{create_rational_from_i128, create_rational_from_i128_with_cancellation};
use crate::{
    IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, common::observe, gcd_natural,
    gcd_copy::copy_gcd_limbs, gcd_prefix::gcd_prefix,
    integer_from_parts, natural_from_canonical_limbs, rational_capacity::check_rational_outputs,
    rational_exact::exact_rational_quotient,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 正分母、互素及唯一零0/1的精确有理数；不拥有或改写底层存储。
/// 字段由完整规范化、互素检查或已检查不可变拥有值的受控重借形成。
/// 两输出backing须存活到最后使用；输入、scratch、容量和token不成为寿命依赖。
pub struct RationalRef<'n, 'd> {
    numerator: IntegerRef<'n>,
    denominator: NaturalRef<'d>,
}
impl<'n, 'd> RationalRef<'n, 'd> {
    /// 消费原描述以变更符号，保留其原始 backing 寿命与完整规范资格。
    /// O(1)，不写入幅值或分配。
    pub fn into_negated(self) -> Self {
        Self { numerator: self.numerator.into_negated(), denominator: self.denominator }
    }

    /// 将已规范有理值复制到独占的初始化输出区。只写有效前缀并保留规范资格。
    /// 两区不足在写入前报告表示容量错误。每至多 256 字观察取消，时间线性。
    pub fn copy_to<'o>(&self, slot: crate::RationalSlot<'o>, cancel: CancellationToken<'_>) -> Result<RationalRef<'o, 'o>> {
        observe(cancel)?;
        let n = self.numerator.magnitude();
        let d = self.denominator();
        if n.limbs().len() > slot.numerator.len() || d.limbs().len() > slot.denominator.len() {
            return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
        }
        copy_normalized(n.limbs(), d.limbs(), slot.numerator, slot.denominator,
            &NaturalCapacity::for_max_bits(n.bit_len())?, &NaturalCapacity::for_max_bits(d.bit_len())?,
            self.numerator.sign(), cancel)
    }

    /// 从规范有符号整数重借分母为一的有理数。互素性直接由分母为 1 保证。
    /// 分母幅值必须恰为 `[1]`。O(1)，取消优先，无幅值工作区。
    pub fn from_unit_denominator(
        numerator: IntegerRef<'n>, denominator: NaturalRef<'d>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        if denominator.limbs() != [1] { return Err(Error::new(ErrorCode::CandidateRejected)); }
        Ok(Self { numerator, denominator })
    }

    /// 反转同一规范有理数的符号。幅值保持原样，严格正分母、互素性和唯一零均保持。
    /// O(1)，不申请工作区或重新求最大公约数。
    pub fn negated(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        observe(cancel)?;
        let sign = match self.numerator.sign() {
            IntegerSign::Zero => IntegerSign::Zero,
            IntegerSign::Positive => IntegerSign::Negative,
            IntegerSign::Negative => IntegerSign::Positive,
        };
        let n = natural_from_canonical_limbs(self.numerator.magnitude().limbs(), cancel)?;
        let d = natural_from_canonical_limbs(self.denominator.limbs(), cancel)?;
        Ok(RationalRef { numerator: integer_from_parts(sign, n, cancel)?, denominator: d })
    }

    /// 从不可变规范整数幅值重借精确有理数。分母必须为正且分子分母互素。
    /// 四个初始化独占槽按 GCD 的 K/K+1 位许可规划，返回值只借原幅值。
    /// O(K³) 时间、O(K) 位工作区，无分配。未约分数据返回 CandidateRejected。
    pub fn check_reduced_parts(
        numerator: IntegerRef<'n>,
        denominator: NaturalRef<'d>,
        [g, x, y, r]: [&mut [u32]; 4],
        capacity: &NaturalCapacity,
        scratch_capacity: &NaturalCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        if denominator.limbs().is_empty() {
            return Err(Error::new(ErrorCode::CandidateRejected));
        }
        let gcd = gcd_natural(numerator.magnitude(), &denominator, g, x, y, r, capacity, scratch_capacity, cancel)?;
        if gcd.limbs() != [1] {
            return Err(Error::new(ErrorCode::CandidateRejected));
        }
        Ok(Self { numerator, denominator })
    }

    /// 共享读取规范分子，引用绑定self；O(1)，无分配、取消观察或可写共享状态。
    pub fn numerator<'s>(&'s self) -> &'s IntegerRef<'n> {
        &self.numerator
    }
    /// 共享读取严格正的规范分母，引用绑定self；O(1)，无分配、取消观察或权限转移。
    pub fn denominator<'s>(&'s self) -> &'s NaturalRef<'d> {
        &self.denominator
    }
}
/// 精确规范化两个合法整数之商，先取消、再拒零分母，不由零分子提前成功。
/// 四容量对应U/D/K/K+1位，六初始化片Qn/Qd/G/X/Y/Z彼此独占且不交活输入；
/// 全部许可及完整初始化长度在写前检查，失败IIV且上下文为空、六片保持。
/// 零分子、单位分母或 gcd 为 1 时复制规范前缀；其余路径复用 Z 核两次商余为空。
/// 任一失败不交付半值、不支持续跑。
/// 成功分母>0且互素，零唯一0/1；仅借Qn/Qd，可立即复用或释放G/XYZ。
/// U/D为两幅值位长、K=max(U,D)，保守时间O(K³)、工作区O(K)位、控制O(1)。
/// 不分配、无unsafe或共享可写状态；取消沿gcd、商余有界段及最后整数工厂传播。
pub fn normalize_rational<'n, 'd>(
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
    numerator_output: &'n mut [u32],
    denominator_output: &'d mut [u32],
    gcd_output: &mut [u32],
    x: &mut [u32],
    y: &mut [u32],
    z: &mut [u32],
    numerator_capacity: &NaturalCapacity,
    denominator_capacity: &NaturalCapacity,
    gcd_capacity: &NaturalCapacity,
    scratch_capacity: &NaturalCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    let observed = observe(cancel);
    match observed {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let n_preflight: &[u32] = numerator_output;
    let d_preflight: &[u32] = denominator_output;
    let g_preflight: &[u32] = gcd_output;
    let x_preflight: &[u32] = x;
    let y_preflight: &[u32] = y;
    let z_preflight: &[u32] = z;
    let checked = check_rational_outputs(
        numerator,
        denominator,
        n_preflight,
        d_preflight,
        g_preflight,
        x_preflight,
        y_preflight,
        z_preflight,
        numerator_capacity,
        denominator_capacity,
        gcd_capacity,
        scratch_capacity,
    );
    match checked {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let numerator_sign = numerator.sign();
    let denominator_sign = denominator.sign();
    let signs = (numerator_sign, denominator_sign);
    let result_sign = match signs {
        (IntegerSign::Zero, IntegerSign::Positive) | (IntegerSign::Zero, IntegerSign::Negative) => {
            IntegerSign::Zero
        }
        (IntegerSign::Positive, IntegerSign::Positive)
        | (IntegerSign::Negative, IntegerSign::Negative) => IntegerSign::Positive,
        (IntegerSign::Positive, IntegerSign::Negative)
        | (IntegerSign::Negative, IntegerSign::Positive) => IntegerSign::Negative,
        (_, IntegerSign::Zero) => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let numerator_magnitude = numerator.magnitude();
    let denominator_magnitude = denominator.magnitude();
    if matches!(result_sign, IntegerSign::Zero) {
        return copy_normalized(&[], &[1], numerator_output, denominator_output,
            numerator_capacity, denominator_capacity, result_sign, cancel);
    }
    if denominator_magnitude.limbs() == [1] {
        return copy_normalized(numerator_magnitude.limbs(), &[1], numerator_output, denominator_output,
            numerator_capacity, denominator_capacity, result_sign, cancel);
    }
    let work_g = &mut *gcd_output;
    let work_x = &mut *x;
    let work_y = &mut *y;
    let work_z = &mut *z;
    let computed = gcd_natural(
        numerator_magnitude,
        denominator_magnitude,
        work_g,
        work_x,
        work_y,
        work_z,
        gcd_capacity,
        scratch_capacity,
        cancel,
    );
    let g_value = match computed {
        Ok(g_value) => g_value,
        Err(error) => return Err(error),
    };
    let g_ref = &g_value;
    let g_limbs = g_ref.limbs();
    let g_len = g_limbs.len();
    let zero_g = g_len == 0;
    if zero_g {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    if g_limbs == [1] {
        return copy_normalized(numerator_magnitude.limbs(), denominator_magnitude.limbs(),
            numerator_output, denominator_output, numerator_capacity, denominator_capacity,
            result_sign, cancel);
    }
    let work_n = &mut *numerator_output;
    let remainder_n = &mut *z;
    let n_computed = exact_rational_quotient(
        numerator_magnitude,
        g_ref,
        work_n,
        remainder_n,
        numerator_capacity,
        scratch_capacity,
        cancel,
    );
    let n_value = match n_computed {
        Ok(n_value) => n_value,
        Err(error) => return Err(error),
    };
    let work_d = &mut *denominator_output;
    let remainder_d = &mut *z;
    let d_computed = exact_rational_quotient(
        denominator_magnitude,
        g_ref,
        work_d,
        remainder_d,
        denominator_capacity,
        scratch_capacity,
        cancel,
    );
    let d_value = match d_computed {
        Ok(d_value) => d_value,
        Err(error) => return Err(error),
    };
    let d_ref = &d_value;
    let d_limbs = d_ref.limbs();
    let d_len = d_limbs.len();
    let zero_d = d_len == 0;
    if zero_d {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let constructed = integer_from_parts(result_sign, n_value, cancel);
    let integer_value = match constructed {
        Ok(integer_value) => integer_value,
        Err(error) => return Err(error),
    };
    let assembled = RationalRef {
        numerator: integer_value,
        denominator: d_value,
    };
    Ok(assembled)
}

/// 前件是幅值已规范、互素且六槽预检已通过。分母含唯一零表示所需的正单位。
/// 每至多 256 字观察取消。结果只借新输出的有效前缀，保留未使用的尾部。
fn copy_normalized<'n, 'd>(
    numerator: &[u32],
    denominator: &[u32],
    numerator_output: &'n mut [u32],
    denominator_output: &'d mut [u32],
    numerator_capacity: &NaturalCapacity,
    denominator_capacity: &NaturalCapacity,
    sign: IntegerSign,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    let n_used = copy_gcd_limbs(numerator, numerator_output, cancel)?;
    let d_used = copy_gcd_limbs(denominator, denominator_output, cancel)?;
    let n = gcd_prefix(numerator_output, n_used, numerator_capacity.max_bits(), cancel)?;
    let d = gcd_prefix(denominator_output, d_used, denominator_capacity.max_bits(), cancel)?;
    let n = integer_from_parts(sign, n, cancel)?;
    Ok(RationalRef { numerator: n, denominator: d })
}

mod field_table;
pub use field_table::FieldTable;

// 只有不可外部改写的系数槽可重借其已证规范的两个有效前缀。
fn read_table_prefix<'a>(
    sign: IntegerSign, numerator: &'a [u32], denominator: &'a [u32], cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    Ok(RationalRef {
        numerator: integer_from_parts(sign, natural_from_canonical_limbs(numerator, cancel)?, cancel)?,
        denominator: natural_from_canonical_limbs(denominator, cancel)?,
    })
}
