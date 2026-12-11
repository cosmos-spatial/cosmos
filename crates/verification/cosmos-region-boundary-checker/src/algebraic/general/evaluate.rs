//! 每次谓词仅合并实际使用的四个以内的有理源根，局部算术不修改来源。
mod basis;
mod import;
mod operation;
pub(super) use operation::base;

use self::basis::Basis;
use super::numbers::ValueRef;
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, ErrorCode, Result};
use cosmos_intersection::algebraic_pair::AlgebraicCoordinateFormula;
use cosmos_numeric::{RadicalWorkspace, RationalRef};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Evaluator<'l, 'c> {
    pub(super) ledger: &'l ResourceLedger,
    words: Option<BudgetedScratch<'l, u32>>,
    pub(super) cancel: CancellationToken<'c>,
}

impl<'l, 'c> Evaluator<'l, 'c> {
    pub(super) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { ledger, words: None, cancel }
    }

    /// @brief 将实际操作数合入共同根基并运行固定结构的计算。
    /// @pre action 可在有理暂存位宽不足时重放，Err 路径不可交付任何可用值。
    /// @post 任何临时行号都不在此计算之外解释。
    pub(super) fn run<const N: usize, T>(
        &mut self,
        values: [ValueRef<'_>; N],
        rows: usize,
        mut action: impl FnMut(&mut RadicalWorkspace<'_, '_, '_>, &[&RationalRef<'_, '_>], [AlgebraicCoordinateFormula; N]) -> Result<T>,
    ) -> Result<T> {
        observe(self.cancel)?;
        let basis = Basis::new(&values, self.cancel)?;
        let cancel = self.cancel;
        let check_width = basis.limbs.checked_add(1).ok_or_else(capacity_error)?;
        let check_words = check_width.checked_mul(4).ok_or_else(capacity_error)?;
        let mut width = basis.limbs.checked_mul(4).and_then(|n| n.checked_add(8)).ok_or_else(capacity_error)?;
        loop {
            let arithmetic = RadicalWorkspace::words(rows, basis.count, width)?;
            let words = self.workspace(check_words.checked_add(arithmetic).ok_or_else(capacity_error)?)?;
            let (check, words) = words.split_at_mut(check_words);
            let roots = basis.checked_roots(check, check_width, cancel)?;
            let unit = cosmos_numeric::field_integer(cosmos_numeric::IntegerSign::Positive, &[1], cancel)?;
            let root_refs = roots.each_ref().map(|root| root.as_ref().unwrap_or(&unit));
            let root_refs = &root_refs[..basis.count];
            let mut work = RadicalWorkspace::new(words, rows, root_refs, width, cancel)?;
            let mut formulas: [_; N] = core::array::from_fn(|_| None);
            for (i, (formula, value)) in formulas.iter_mut().zip(values).enumerate() {
                *formula = Some(import::value(&mut work, value, basis.masks[i], check, check_width, cancel)?);
            }
            let mut imported = [AlgebraicCoordinateFormula {
                numerator: cosmos_numeric::RadicalExpression { constant: 0, weight: 0, radicand: 0 },
                denominator: 0,
            }; N];
            for (target, value) in imported.iter_mut().zip(formulas) {
                *target = value.ok_or_else(crate::error::rejected)?;
            }
            match action(&mut work, root_refs, imported) {
                Err(error) if error.code == ErrorCode::RepresentationCapacityExceeded => {
                    width = width.checked_mul(2).ok_or_else(capacity_error)?;
                }
                result => return result,
            }
        }
    }

    pub(super) fn workspace(&mut self, size: usize) -> Result<&mut [u32]> {
        if self.words.as_ref().map_or(0, |words| words.as_slice().len()) < size {
            drop(self.words.take());
            self.words = Some(BudgetedScratch::try_allocate_filled(self.ledger, size, 0u32, self.cancel)?);
        }
        Ok(self.words.as_mut().map_or(&mut [], BudgetedScratch::as_mut_slice))
    }
}
