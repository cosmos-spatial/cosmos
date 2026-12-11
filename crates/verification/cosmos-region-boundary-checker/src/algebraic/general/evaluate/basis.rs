use super::{ValueRef, import};
use crate::error::capacity_error;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::RationalRef;

/// 精确相同的有理根可共用位置。其他相关根保留各自位置，后续由真实符号归约。
pub(super) struct Basis<'a, const N: usize> {
    roots: [Option<RationalInputLimbs<'a>>; 4],
    pub(super) masks: [[usize; 2]; N],
    pub(super) count: usize,
    pub(super) limbs: usize,
}

impl<'a, const N: usize> Basis<'a, N> {
    pub(super) fn new(values: &[ValueRef<'a>; N], cancel: CancellationToken<'_>) -> Result<Self> {
        let mut basis = Self { roots: [None; 4], masks: [[0; 2]; N], count: 0, limbs: 1 };
        for (i, &value) in values.iter().enumerate() {
            crate::error::observe(cancel)?;
            for j in 0..value.root_count() {
                let root = value.root(j)?;
                let mut known = None;
                for (k, item) in basis.roots[..basis.count].iter().flatten().enumerate() {
                    crate::error::observe(cancel)?;
                    if same(item.numerator, root.numerator, cancel)?
                        && same(item.denominator, root.denominator, cancel)?
                    {
                        known = Some(k);
                        break;
                    }
                }
                if !matches!(root.sign, cosmos_numeric::IntegerSign::Positive) {
                    return Err(crate::error::rejected());
                }
                let axis = match known {
                    Some(axis) => axis,
                    None => {
                        let axis = basis.count;
                        *basis.roots.get_mut(axis).ok_or_else(capacity_error)? = Some(root);
                        basis.count += 1;
                        axis
                    }
                };
                if j == 1 && basis.masks[i][0] == 1 << axis {
                    return Err(crate::error::rejected());
                }
                basis.masks[i][j] = 1 << axis;
                basis.measure(root);
            }
            for part in 0..4 {
                for mask in 0..1 << value.root_count() { basis.measure(value.coefficient(part, mask)?); }
            }
        }
        Ok(basis)
    }

    pub(super) fn checked_roots(
        &self, work: &mut [u32], width: usize, cancel: CancellationToken<'_>,
    ) -> Result<[Option<RationalRef<'a, 'a>>; 4]> {
        let mut roots: [_; 4] = core::array::from_fn(|_| None);
        for (target, source) in roots.iter_mut().zip(self.roots.into_iter().flatten()) {
            *target = Some(import::rational(source, work, width, cancel)?);
        }
        Ok(roots)
    }

    fn measure(&mut self, value: RationalInputLimbs<'_>) {
        self.limbs = self.limbs.max(value.numerator.len()).max(value.denominator.len());
    }
}

fn same(a: &[u32], b: &[u32], cancel: CancellationToken<'_>) -> Result<bool> {
    if a.len() != b.len() { return Ok(false); }
    for (left, right) in a.chunks(256).zip(b.chunks(256)) {
        crate::error::observe(cancel)?;
        if left != right { return Ok(false); }
    }
    Ok(true)
}
