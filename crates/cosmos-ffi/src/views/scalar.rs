//! 将已发布有理、二次或代数标量逐项读为规范幅值，不进行几何转换。
use crate::status::{RANGE, Result};
use cosmos_api::{
    AlgebraicRationalView, AlgebraicScalarPart, IntegerSign, QuadraticBranch,
    bridge::{GridScalar, RationalInputLimbs},
};

#[repr(C)]
pub(crate) struct Info {
    pub form: u32,
    pub source_roots: u32,
    pub branch: i32,
    pub reserved: u32,
}

pub(crate) fn info(value: GridScalar<'_>) -> Info {
    let (form, source_roots, branch) = match value {
        GridScalar::Integer(_) => (0, 0, 0),
        GridScalar::Quadratic(v) => match v.radical {
            None => (0, 0, 0),
            Some((branch, _)) => (1, 0, if matches!(branch, QuadraticBranch::Positive) { 1 } else { -1 }),
        },
        GridScalar::Compact(v) if v.radical_quotient().is_some() => (2, 0, 0),
        GridScalar::Compact(_) => (3, 2, 0),
        GridScalar::General(v) => (4, v.source_root_count() as u32, 0),
    };
    Info { form, source_roots, branch, reserved: 0 }
}

enum Magnitude<'a> {
    Borrowed(&'a [u32]),
    Inline([u32; 4]),
}

impl Magnitude<'_> {
    fn inline(value: u128) -> Self {
        Self::Inline(std::array::from_fn(|i| (value >> (u32::BITS as usize * i)) as u32))
    }

    fn words(&self) -> &[u32] {
        match self {
            Self::Borrowed(words) => words,
            Self::Inline(words) => {
                let count = words.iter().rposition(|&word| word != 0).map_or(0, |i| i + 1);
                &words[..count]
            }
        }
    }
}

pub(crate) struct Coefficient<'a> {
    pub(crate) sign: i32,
    numerator: Magnitude<'a>,
    denominator: Magnitude<'a>,
}

impl<'a> Coefficient<'a> {
    pub(crate) fn words(&self) -> [&[u32]; 2] {
        [self.numerator.words(), self.denominator.words()]
    }

    fn integer(value: i128) -> Self {
        Self { sign: value.signum() as i32, numerator: Magnitude::inline(value.unsigned_abs()),
            denominator: Magnitude::Inline([1, 0, 0, 0]) }
    }

    pub(crate) fn borrowed(value: RationalInputLimbs<'a>) -> Self {
        Self {
            sign: match value.sign {
                IntegerSign::Negative => -1,
                IntegerSign::Zero => 0,
                IntegerSign::Positive => 1,
            },
            numerator: Magnitude::Borrowed(value.numerator),
            denominator: Magnitude::Borrowed(value.denominator),
        }
    }
}

pub(crate) fn algebraic(value: AlgebraicRationalView<'_>) -> RationalInputLimbs<'_> {
    RationalInputLimbs {
        sign: match value.sign() {
            -1 => IntegerSign::Negative,
            0 => IntegerSign::Zero,
            _ => IntegerSign::Positive,
        },
        numerator: value.numerator_limbs(),
        denominator: value.denominator_limbs(),
    }
}

pub(crate) fn coefficient(value: GridScalar<'_>, part: u32, index: usize) -> Result<Coefficient<'_>> {
    let term = match value {
        GridScalar::Integer(v) if (part, index) == (0, 0) => Coefficient::integer(i128::from(v)),
        GridScalar::Quadratic(v) if (part, index) == (0, 0) => Coefficient::borrowed(v.center),
        GridScalar::Quadratic(v) if (part, index) == (2, 0) => {
            Coefficient::borrowed(v.radical.ok_or(RANGE)?.1)
        }
        GridScalar::Compact(v) => {
            let value = if let Some((a, b, radicand)) = v.radical_quotient() {
                match (part, index) {
                    (0, 0) => i128::from(a),
                    (1, 0) => b,
                    (2, 0) => i128::from(radicand),
                    _ => return Err(RANGE),
                }
            } else {
                let (a, weights, roots, d) = v.radical_sum().ok_or(RANGE)?;
                match (part, index) {
                    (0, 0) => a,
                    (1, 0..=1) => i128::from(weights[index]),
                    (3, 0) => i128::from(d),
                    (4, 0..=1) => i128::from(roots[index]),
                    _ => return Err(RANGE),
                }
            };
            Coefficient::integer(value)
        }
        GridScalar::General(v) => {
            let term = match part {
                0 => v.coefficient(AlgebraicScalarPart::Constant, index),
                1 => v.coefficient(AlgebraicScalarPart::Weight, index),
                2 => v.coefficient(AlgebraicScalarPart::Radicand, index),
                3 => v.coefficient(AlgebraicScalarPart::Denominator, index),
                4 => v.source_radicand(index),
                _ => None,
            }.ok_or(RANGE)?;
            Coefficient::borrowed(algebraic(term))
        }
        _ => return Err(RANGE),
    };
    Ok(term)
}
