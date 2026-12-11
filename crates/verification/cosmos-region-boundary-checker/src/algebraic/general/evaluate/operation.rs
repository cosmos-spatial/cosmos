use super::{Evaluator, import};
use crate::algebraic::general::numbers::{Numbers, Value};
use crate::error::{capacity_error, rejected};
use cosmos_foundation::Result;
use cosmos_intersection::{
    RationalInputLimbs, algebraic_pair::{AlgebraicCoordinateFormula, algebraic_coordinate_cmp},
};
use cosmos_numeric::{RadicalExpression, RadicalWorkspace, RationalRef};
use core::cmp::Ordering;

impl Evaluator<'_, '_> {
    pub(in crate::algebraic::general) fn construct_base<const N: usize, const M: usize>(
        &mut self, data: &mut Numbers<'_>, values: [Value; N], rows: usize,
        mut action: impl FnMut(&mut RadicalWorkspace<'_, '_, '_>, [usize; N]) -> Result<[usize; M]>,
    ) -> Result<[Value; M]> {
        let output = self.construct(data, values, rows, |w, values| {
            let zero = w.integer(0)?;
            let one = w.integer(1)?;
            Ok(action(w, values.map(|value| value.numerator.constant))?.map(|row| Some(base(row, zero, one))))
        })?;
        let mut values = [Value::UNSET; M];
        for (slot, value) in values.iter_mut().zip(output) { *slot = value.ok_or_else(rejected)?; }
        Ok(values)
    }

    pub(in crate::algebraic::general) fn compare(&mut self, data: &Numbers<'_>, a: Value, b: Value) -> Result<Ordering> {
        crate::error::observe(self.cancel)?;
        if let Some(order)=a.separates(b) {return Ok(order);}
        self.compare_views(data.get(a)?, data.get(b)?)
    }

    pub(in crate::algebraic::general) fn compare_views(
        &mut self, a: super::ValueRef<'_>, b: super::ValueRef<'_>,
    ) -> Result<Ordering> {
        crate::error::observe(self.cancel)?;
        if a.same_slice(b) { return Ok(Ordering::Equal); }
        self.run([a,b],48,|w,_,[a,b]| algebraic_coordinate_cmp(w,a,b))
    }

    pub(in crate::algebraic::general) fn check_base<const N:usize>(
        &mut self,numbers:&Numbers<'_>,values:[Value;N],limit:usize,
    ) -> Result<()> {
        use crate::error::require;
        let first=numbers.get(*values.first().ok_or_else(rejected)?)?;
        let mut input=[first;N];
        for (slot,id) in input.iter_mut().zip(values) {
            *slot=numbers.get(id)?;
            slot.check_base()?;
        }
        let basis=super::Basis::new(&input,self.cancel)?;
        require(basis.count<=limit)
    }

    pub(in crate::algebraic::general) fn sign(&mut self, data: &Numbers<'_>, value: Value) -> Result<Ordering> {
        self.run([data.get(value)?], 14, |w, _, [value]| w.sign_expression(value.numerator))
    }

    /// @brief 在当前操作数共域内构造新的持有值。暂存阶段只复制完整系数。
    /// @pre 输出根数至多二，且由同次推导选择真实分支和严格正的分母。
    pub(in crate::algebraic::general) fn construct<const N: usize, const M: usize>(
        &mut self,
        data: &mut Numbers<'_>,
        values: [Value; N],
        rows: usize,
        mut action: impl FnMut(&mut RadicalWorkspace<'_, '_, '_>, [AlgebraicCoordinateFormula; N]) -> Result<[Option<AlgebraicCoordinateFormula>; M]>,
    ) -> Result<[Option<Value>; M]> {
        let cancel = self.cancel;
        let ledger = self.ledger;
        let mut borrowed = [None; N];
        for (slot, input) in borrowed.iter_mut().zip(values) { *slot = Some(data.get(input)?); }
        let borrowed = borrowed.map(|value| value.ok_or_else(rejected));
        let mut ready = [None; N];
        for (slot, input) in ready.iter_mut().zip(borrowed) { *slot = Some(input?); }
        let ready = ready.map(|value| value.expect("全部输入有对应视图"));
        let (stage, values) = self.run(ready, rows, |w, roots, formulas| {
            let output = action(w, formulas)?;
            let mut stage = Numbers::new(ledger)?;
            let mut results = [None; M];
            for (slot, value) in results.iter_mut().zip(output) {
                if let Some(value) = value { *slot = Some(stage.append(roots, w, value, cancel)?); }
            }
            Ok((stage, results))
        })?;
        let base = data.extend_from(&stage, cancel)?;
        let mut result = [None; M];
        for (slot, value) in result.iter_mut().zip(values) {
            *slot = value.map(|index| index.relocated(base)).transpose()?;
        }
        Ok(result)
    }

    pub(in crate::algebraic::general) fn rational<'a>(&mut self, r: RationalInputLimbs<'a>) -> Result<RationalRef<'a, 'a>> {
        let cancel = self.cancel;
        let width = r.numerator.len().max(r.denominator.len()).checked_add(1).ok_or_else(capacity_error)?;
        let check = self.workspace(width.checked_mul(4).ok_or_else(capacity_error)?)?;
        import::rational(r, check, width, cancel)
    }
}

pub(in crate::algebraic::general) fn base(constant: usize, zero: usize, one: usize) -> AlgebraicCoordinateFormula {
    AlgebraicCoordinateFormula {
        numerator: RadicalExpression { constant, weight: zero, radicand: zero },
        denominator: one,
    }
}
