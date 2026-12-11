use super::fraction::Fraction;
use crate::{error::{capacity_error, rejected, require}, publication::{
    RegionRational, encode::Writer, separate::compare::width,
}};
use cosmos_foundation::{CancellationToken, ErrorCode, Result};
use cosmos_intersection::{RationalInputLimbs, check_rational_input};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, NaturalCapacity, RationalRef, same_rational};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// 一个实际需要时申请的十槽工作区。定容、编码、冻结检验顺序复用同一所有者。
pub(super) struct Wide<'l, 'c> {
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
    slot_width: usize,
    scratch: Option<BudgetedScratch<'l, u32>>,
}

impl<'l, 'c> Wide<'l, 'c> {
    /// @brief 规划宽字段的精确有理乘法及独立商验证。
    /// @pre F、K 分别上界源字段及两个倍率任何幅值的位长。
    /// @note 目标至多 F+K 位，实际目标除以源的工作槽至多 2F+K+2 位。
    pub(super) fn new(source_bits: u64, factor_bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let bits = source_bits.checked_mul(2).and_then(|n| n.checked_add(factor_bits))
            .and_then(|n| n.checked_add(2)).ok_or_else(capacity_error)?;
        let slot_width = NaturalCapacity::for_max_bits(bits)?.limb_capacity();
        Ok(Self { ledger, cancel, slot_width, scratch: None })
    }

    fn buffer(&mut self) -> Result<&mut [u32]> {
        if self.scratch.is_none() {
            let width = self.slot_width;
            let words = FieldStorage::<1>::words([width], width)?;
            self.scratch = Some(BudgetedScratch::try_allocate_filled(self.ledger, words, 0, self.cancel)?);
        }
        Ok(self.scratch.as_mut().ok_or_else(rejected)?.as_mut_slice())
    }

    /// @brief 用现有多字有理原语写一个规范缩放字段。
    /// @complexity L 是字段及倍率的最大位长。时间 O(L³)，共享暂存 O(F+K) 位。
    pub(super) fn write(&mut self, source: RegionRational<'_>, factor: Fraction, out: &mut Writer<'_, '_>) -> Result<()> {
        let slots = self.slot_width;
        let cancel = self.cancel;
        let buffer = self.buffer()?;
        let source = checked(source.into(), width(source), buffer, cancel)?;
        let words = factor.words();
        let factor = checked(words.input(), factor.bits(), buffer, cancel)?;
        let FieldStorage { slots: [output], mut arithmetic } = FieldStorage::from_buffer(buffer, [slots], slots)?;
        let image = FieldArithmetic { workspace: &mut arithmetic, cancel }.mul(&source, &factor, output)?;
        out.rational(&image)
    }

    /// @brief 对实际冻结幅值核既约性、符号及目标除以原字段之商。
    /// @pre 源已发布，factor 为严格正既约值。
    /// @complexity L 是字段及倍率的最大位长。时间 O(L³)，共享暂存 O(F+K) 位。
    pub(super) fn check(&mut self, source: RegionRational<'_>, target: RegionRational<'_>, factor: Fraction) -> Result<()> {
        require(core::mem::discriminant(&source.sign()) == core::mem::discriminant(&target.sign()))?;
        if matches!(source.sign(), IntegerSign::Zero) {
            return require(target.numerator_limbs().is_empty() && target.denominator_limbs() == [1]);
        }
        let source_bits = width(source);
        let target_bits = width(target);
        let max_target_bits = source_bits.checked_add(factor.bits()).ok_or_else(capacity_error)?;
        require(target_bits <= max_target_bits)?;
        let slots = self.slot_width;
        let cancel = self.cancel;
        let buffer = self.buffer()?;
        let source = checked(source.into(), source_bits, buffer, cancel)?;
        let target = checked(target.into(), target_bits, buffer, cancel)?;
        let words = factor.words();
        let factor = checked(words.input(), factor.bits(), buffer, cancel)?;
        let FieldStorage { slots: [output], mut arithmetic } = FieldStorage::from_buffer(buffer, [slots], slots)?;
        let quotient = FieldArithmetic { workspace: &mut arithmetic, cancel }.div(&target, &source, output)?;
        require(same_rational(&quotient, &factor, cancel)?)
    }
}

fn checked<'a>(input: RationalInputLimbs<'a>, bits: u64, work: &mut [u32], cancel: CancellationToken<'_>) -> Result<RationalRef<'a, 'a>> {
    let capacity = NaturalCapacity::for_max_bits(bits.max(1))?;
    let scratch = NaturalCapacity::for_max_bits(bits.max(1).checked_add(1).ok_or_else(capacity_error)?)?;
    check_rational_input(input, work, &capacity, &scratch, cancel).map_err(|error| {
        if matches!(error.code, ErrorCode::ContractMismatch | ErrorCode::InternalInvariantViolation) { rejected() }
        else { error }
    })
}

pub(super) fn control() -> u64 {
    size_of::<(
        [Wide<'_, '_>; 3], [BudgetedScratch<'_, u32>; 4], [FieldStorage<'_, 1>; 4],
        [NaturalCapacity; 12], [RationalRef<'_, '_>; 16], [RationalInputLimbs<'_>; 10],
        [FieldArithmetic<'_, '_, '_>; 4], [usize; 16], [CancellationToken<'_>; 8],
    )>() as u64
}
