//! 从不可变幅值重借受检数值，共用于封存检查和已发布边再输入。
use crate::overlap_preflight::{invalid, observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    IntegerSign, NaturalCapacity, QuadraticBranch, QuadraticRef, RationalRef, integer_from_parts,
    natural_from_canonical_limbs, rational_square_capacity,
};

/// 有理数的只读输入描述。字段可分别提供，几何计算须使用受检重借后的视图。
#[derive(Clone, Copy)]
pub struct RationalInputLimbs<'a> {
    pub sign: IntegerSign,
    pub numerator: &'a [u32],
    pub denominator: &'a [u32],
}

impl<'a> RationalInputLimbs<'a> {
    pub(crate) fn component_bits(self, cancel: CancellationToken<'_>) -> Result<u64> {
        let [n, d] = self.magnitudes(cancel)?;
        Ok(n.bit_len().max(d.bit_len()))
    }

    fn magnitudes(self, cancel: CancellationToken<'_>) -> Result<[cosmos_numeric::NaturalRef<'a>; 2]> {
        observe(cancel)?;
        if self.numerator.last() == Some(&0)
            || self.denominator.last() == Some(&0)
            || matches!(self.sign, IntegerSign::Zero) != self.numerator.is_empty()
        {
            return Err(rejected());
        }
        Ok([
            natural_from_canonical_limbs(self.numerator, cancel)?,
            natural_from_canonical_limbs(self.denominator, cancel)?,
        ])
    }
}

/// 二次坐标按有理中心和可选的带符号根项组织。
#[derive(Clone, Copy)]
pub struct QuadraticInputLimbs<'a> {
    pub center: RationalInputLimbs<'a>,
    pub radical: Option<(QuadraticBranch, RationalInputLimbs<'a>)>,
}

/// 验证分子、分母的规范幅值、符号、正分母及互素性，再借用完整幅值。
/// 使用四个按 `scratch` 等宽的已初始化槽，工作区须独占并与输入分离。
/// K 为实际有理分量最大位数，时间 O(K³)，所占工作区由两个容量许可决定。
/// 失败不交付有理数，成功视图仅借原幅值。
pub fn check_rational_input<'a>(
    value: RationalInputLimbs<'a>,
    workspace: &mut [u32],
    capacity: &NaturalCapacity,
    scratch: &NaturalCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    let [n, d] = value.magnitudes(cancel)?;
    let numerator = integer_from_parts(value.sign, n, cancel)?;
    let [g, x, y, r] = slots(workspace, [scratch.limb_capacity(); 4])?;
    RationalRef::check_reduced_parts(numerator, d, [g, x, y, r], capacity, scratch, cancel)
}

/// 把已核验的有理分量重借为二次值，无理分支检查根内数为正且非平方。
/// 使用独占的已初始化工作区，工作宽度沿用实际根分类容量。
/// K 为根内数最大分量位数，无理检查用 O(K²) 时间、O(K) 位存储。
/// 成功视图仅借原有理描述符，暂存可立即复用。
pub fn check_quadratic_input<'a, 'n, 'd>(
    center: &'a RationalRef<'n, 'd>,
    radical: Option<(QuadraticBranch, &'a RationalRef<'n, 'd>)>,
    workspace: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<QuadraticRef<'a, 'n, 'd>> {
    observe(cancel)?;
    let Some((branch, b)) = radical else {
        return Ok(QuadraticRef::rational(center));
    };
    let (s, r, c) = rational_square_capacity(b)?;
    let [root, remainder, threshold] =
        slots(workspace, [s.limb_capacity(), r.limb_capacity(), c.limb_capacity()])?;
    QuadraticRef::checked_irrational(center, branch, b, root, remainder, threshold, &s, &r, &c, cancel)?
        .ok_or_else(rejected)
}

fn slots<const N: usize>(workspace: &mut [u32], widths: [usize; N]) -> Result<[&mut [u32]; N]> {
    let required = widths.into_iter().try_fold(0usize, usize::checked_add).ok_or_else(invalid)?;
    if workspace.len() < required {
        return Err(invalid());
    }
    let mut remaining = workspace;
    Ok(core::array::from_fn(|index| {
        let (first, tail) = core::mem::take(&mut remaining).split_at_mut(widths[index]);
        remaining = tail;
        first
    }))
}

fn rejected() -> Error {
    Error::new(ErrorCode::CandidateRejected)
}
