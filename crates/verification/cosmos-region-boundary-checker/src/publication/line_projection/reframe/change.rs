//! 取新方向的一个非零分量建立仿射参数关系，用另一轴验证同一直线。
use super::super::{
    PublishedLineProjection as Projection, arena::{write_rational, write_value},
    scalar::{Numbers, Scalar, Value},
};
use crate::{error::{observe, rejected, require}, publication::encode::Writer};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch::{self, Negative, Positive}, RationalRef,
    same_rational,
};

pub(super) struct Change<'a> {
    offset: RationalRef<'a, 'a>,
    scale: RationalRef<'a, 'a>,
    squared: RationalRef<'a, 'a>,
    reverse: bool,
}

fn invalid() -> Error {
    Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None }
}

impl<'a> Change<'a> {
    /// 两帧均已验证有理分量规范且方向非零。比例必须非零，故正反两向都是双射。
    pub(super) fn new(
        from: &[RationalRef<'_, '_>; 4], to: &[RationalRef<'_, '_>; 4],
        storage: FieldStorage<'a, 6>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let k = usize::from(matches!(to[2].numerator().sign(), IntegerSign::Zero));
        let j = 1 - k;
        if matches!(from[k + 2].numerator().sign(), IntegerSign::Zero) { return Err(invalid()); }
        let FieldStorage { slots: [offset, scale, squared, diff, mut term, other], mut arithmetic } = storage;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let delta = ops.sub(&from[k], &to[k], diff)?;
        let offset = ops.div(&delta, &to[k + 2], offset)?;
        let scale = ops.div(&from[k + 2], &to[k + 2], scale)?;
        let shift = ops.mul(&offset, &to[j + 2], term.reborrow())?;
        let origin = ops.add(&to[j], &shift, other)?;
        if !same_rational(&origin, &from[j], cancel)? { return Err(invalid()); }
        let direction = ops.mul(&scale, &to[j + 2], term)?;
        if !same_rational(&direction, &from[j + 2], cancel)? { return Err(invalid()); }
        let squared = ops.mul(&scale, &scale, squared)?;
        let reverse = matches!(scale.numerator().sign(), IntegerSign::Negative);
        Ok(Self { offset, scale, squared, reverse })
    }

    /// 非平方正有理数乘非零有理平方仍为非平方。有理中心与带号根项分别变换。
    fn endpoint<'o>(
        &self, value: Value<'_>, storage: FieldStorage<'o, 3>, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Scalar<'o>> {
        let input = numbers.scalar(value)?;
        let FieldStorage { slots: [out, root, temp], mut arithmetic } = storage;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel: numbers.cancel };
        let moved = ops.mul(&self.scale, &input.center, temp)?;
        let center = ops.add(&moved, &self.offset, out)?;
        let radical = input.radical.map(|(sign, r)| {
            let sign: QuadraticBranch = match (sign, self.reverse) {
                (branch, false) => branch,
                (Positive, true) => Negative,
                (Negative, true) => Positive,
            };
            Ok((sign, ops.mul(&r, &self.squared, root)?))
        }).transpose()?;
        Ok(Scalar { center, radical })
    }

    /// 定容与写入均按目标次序遍历。区间个数不变，严格间隙由比例非零保证。
    pub(super) fn encode(
        &self, source: &Projection, target: [RationalInputLimbs<'_>; 4], output: Option<&mut [u32]>,
        slots: usize, work: &mut [u32], numbers: &mut Numbers<'_, '_>,
    ) -> Result<usize> {
        let count = source.interval_count();
        let records = count.checked_add(1).ok_or_else(crate::error::capacity_error)?;
        let mut writer = Writer::new(output, records, numbers.cancel);
        writer.begin_record()?;
        for component in target { write_rational(&mut writer, component)?; }
        for i in 0..count {
            observe(numbers.cancel)?;
            let id = if self.reverse { count - 1 - i } else { i };
            let row = source.interval(id).ok_or_else(rejected)?;
            let ends = if self.reverse { [row.end, row.start] } else { [row.start, row.end] };
            writer.begin_record()?;
            writer.word(usize::from(row.is_point))?;
            for value in ends {
                let storage = FieldStorage::from_buffer(work, [slots; 3], slots)?;
                let next = self.endpoint(value.into(), storage, numbers)?;
                write_value(&mut writer, next.input())?;
            }
        }
        let (n, words) = writer.finish()?;
        require(n == records)?;
        Ok(words)
    }
}
