use super::{Carrier, Point, SourceEdge};
use crate::algebraic::general::{evaluate::Evaluator, numbers::Numbers};
use crate::{PublishedRegion, error::{capacity_error, rejected}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{FragmentInputLimbs,QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch, same_rational};

const ZERO: RationalInputLimbs<'static> = RationalInputLimbs { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
const ONE: RationalInputLimbs<'static> = RationalInputLimbs { sign: IntegerSign::Positive, numerator: &[1], denominator: &[1] };
const MINUS_ONE: RationalInputLimbs<'static> = RationalInputLimbs { sign: IntegerSign::Negative, numerator: &[1], denominator: &[1] };

impl SourceEdge {
    pub(in crate::algebraic::general) fn read(
        source: &PublishedRegion,
        edge: usize,
        numbers: &mut Numbers<'_>,
        evaluator: &mut Evaluator<'_, '_>,
    ) -> Result<Self> {
        Self::from_raw(source.edge_input(edge,evaluator.cancel)?,numbers,evaluator)
    }

    /// 从已发布旧域或规范支撑的共同只读线弧字段构造本调用的局部值。
    pub(in crate::algebraic::general) fn from_raw(
        raw:FragmentInputLimbs<'_>,numbers:&mut Numbers<'_>,evaluator:&mut Evaluator<'_, '_>,
    ) -> Result<Self> {
        let cancel = evaluator.cancel;
        let [a, b, c] = raw.coefficients;
        let a = numbers.append_rational(a, cancel)?;
        let b = numbers.append_rational(b, cancel)?;
        let c_value = numbers.append_rational(c, cancel)?;
        let carrier = if raw.arc_direction.is_some() {
            let radius = numbers.append_quadratic(c, [ZERO, ONE], cancel)?;
            Carrier::Circle { center: [a, b], rho: c_value, radius }
        } else {
            let [c_negative] = evaluator.construct_base(numbers, [c_value], 12, |w, [c]| {
                let zero = w.integer(0)?;
                Ok([w.sub(zero, c)?])
            })?;
            Carrier::Line([a, b, c_negative])
        };
        let [start, end] = raw.endpoints;
        Ok(Self {
            carrier,
            endpoints: [
                source_point(start, numbers, evaluator)?,
                source_point(end, numbers, evaluator)?,
            ],
            arc: raw.arc_direction,
        })
    }
}

pub(in crate::algebraic::general) fn source_point(
    point: [QuadraticInputLimbs<'_>; 2], numbers: &mut Numbers<'_>, e: &mut Evaluator<'_, '_>,
) -> Result<Point> {
    let cancel = e.cancel;
    let reference = point.iter().find_map(|p| p.radical.map(|(_, root)| root));
    let mut result = [crate::algebraic::general::numbers::Value::UNSET; 2];
    for (coordinate, output) in point.into_iter().zip(result.iter_mut()) {
        *output = match coordinate.radical {
            None => numbers.append_rational(coordinate.center, cancel)?,
            Some((branch, root)) => {
                let reference = reference.ok_or_else(rejected)?;
                let source = e.rational(root)?;
                let target = e.rational(reference)?;
                let sign = if matches!(branch, QuadraticBranch::Positive) { ONE } else { MINUS_ONE };
                if same_rational(&source, &target, cancel)? {
                    numbers.append_quadratic(reference, [coordinate.center, sign], cancel)?
                } else {
                    // 旧 Region 已证此点两轴同域。用确切根比换基，使端帽的两坐标仍只依赖一根。
                    let width = root.numerator.len().max(root.denominator.len())
                        .checked_add(reference.numerator.len().max(reference.denominator.len()))
                        .and_then(|n| n.checked_add(2)).ok_or_else(capacity_error)?;
                    let size = FieldStorage::<2>::words([width; 2], width)?;
                    let mut storage = FieldStorage::from_buffer(e.workspace(size)?, [width; 2], width)?;
                    let [out, ratio] = &mut storage.slots;
                    let mut arithmetic = FieldArithmetic { cancel, workspace: &mut storage.arithmetic };
                    let factor = arithmetic.rebase(&source, &target, out.reborrow(), ratio.reborrow())?
                        .ok_or_else(rejected)?;
                    let weight = RationalInputLimbs {
                        sign: sign.sign,
                        numerator: factor.numerator().magnitude().limbs(),
                        denominator: factor.denominator().limbs(),
                    };
                    numbers.append_quadratic(reference, [coordinate.center, weight], cancel)?
                }
            }
        };
    }
    Ok(result)
}

pub(super) fn positive_sqrt(
    value: crate::algebraic::general::numbers::Value,
    numbers: &mut Numbers<'_>,
    ledger: &cosmos_runtime::ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<crate::algebraic::general::numbers::Value> {
    let mut staged = Numbers::new(ledger)?;
    let value = numbers.get(value)?;
    if value.root_count() != 0 { return Err(rejected()); }
    let root = value.coefficient(0, 0)?;
    if !matches!(root.sign, IntegerSign::Positive) { return Err(rejected()); }
    let result = staged.append_quadratic(root, [ZERO, ONE], cancel)?;
    let start = numbers.extend_from(&staged, cancel)?;
    result.relocated(start)
}
