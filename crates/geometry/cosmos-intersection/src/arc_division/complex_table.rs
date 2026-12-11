//! 以同一有限根基表示的复数，专用于精确圆相位与点积。

use super::invariant;
use crate::PointComponents;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, RadicalTable, RationalRef, RationalSlot, same_rational,
};
use core::cmp::Ordering;

pub(super) struct ComplexTable<'a> {
    pub re: RadicalTable<'a>,
    pub im: RadicalTable<'a>,
}

pub(super) struct AlgebraWork<'w, 'a, 'c> {
    pub ops: FieldArithmetic<'w, 'a, 'c>,
    pub products: &'w mut [RationalSlot<'a>; 6],
    pub sign: &'w mut [RationalSlot<'a>; 13],
}

pub(super) fn slots<'s, const N: usize>(
    chunk: &'s mut [RationalSlot<'_>],
) -> Result<[RationalSlot<'s>; N]> {
    let values: &mut [RationalSlot<'_>; N] = chunk.try_into().map_err(|_| invariant())?;
    Ok(values.each_mut().map(RationalSlot::reborrow))
}

pub(super) fn array_mut<'s, 'a, const N: usize>(
    chunk: &'s mut [RationalSlot<'a>],
) -> Result<&'s mut [RationalSlot<'a>; N]> {
    chunk.try_into().map_err(|_| invariant())
}

impl<'a> ComplexTable<'a> {
    pub(super) fn new(storage: &'a mut [RationalSlot<'_>], roots: usize) -> Result<Self> {
        let (re, im) = storage.split_at_mut(8);
        Ok(Self {
            re: RadicalTable::new(slots(re)?, roots)?,
            im: RadicalTable::new(slots(im)?, roots)?,
        })
    }

    pub(super) fn copy_from(
        &mut self,
        input: &ComplexTable<'_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        self.re.copy_from(&input.re, cancel)?;
        self.im.copy_from(&input.im, cancel)
    }

    pub(super) fn multiply(
        &mut self,
        a: &ComplexTable<'_>,
        b: &ComplexTable<'_>,
        roots: &[&RationalRef<'_, '_>],
        products: &mut [RationalSlot<'_>; 6],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        self.re
            .pair_products([(&a.re, &b.re), (&a.im, &b.im)], true, roots, products, ops)?;
        self.im.pair_products(
            [(&a.re, &b.im), (&a.im, &b.re)],
            false,
            roots,
            products,
            ops,
        )
    }

    /// 把一个实际点写进同根基的相对复坐标。输入根基掩码非零时只写常数项及该掩码。
    /// conjugate 同时反转虚部常数和根项，不能只切换根内数符号。
    pub(super) fn point(
        &mut self,
        point: &PointComponents<'_, '_, '_, '_>,
        center: [&RationalRef<'_, '_>; 2],
        mask: usize,
        conjugate: bool,
        tmp: &mut RationalSlot<'_>,
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<()> {
        let cancel = ops.cancel;
        for (index, table) in [&mut self.re, &mut self.im].into_iter().enumerate() {
            let offset = ops.sub(point.center[index], center[index], tmp.reborrow())?;
            let flip = conjugate && index == 1;
            let offset = if flip { offset.into_negated() } else { offset };
            table.set(0, &offset, cancel)?;
            if mask != 0 {
                let factor = &point.coefficients[index];
                if flip {
                    table.set(mask, &factor.negated(cancel)?, cancel)?;
                } else {
                    table.set(mask, factor, cancel)?;
                }
            }
        }
        Ok(())
    }
}

/// 相同的规范根内数共享一个变量。其他根仍可存在代数关系。
pub(super) fn point_basis<'s, 'n, 'd>(
    points: &[PointComponents<'s, 'n, 'd, '_>; 3],
    zero: &'s RationalRef<'n, 'd>,
    cancel: CancellationToken<'_>,
) -> Result<([&'s RationalRef<'n, 'd>; 3], [usize; 3], usize)> {
    let mut roots = [zero; 3];
    let mut masks = [0; 3];
    let mut k = 0;
    for (point, mask) in points.iter().zip(&mut masks) {
        let Some(d) = point.radicand else {
            continue;
        };
        let mut index = k;
        for (i, root) in roots[..k].iter().enumerate() {
            if same_rational(d, root, cancel)? {
                index = i;
                break;
            }
        }
        if index == k {
            roots[k] = d;
            k += 1;
        }
        *mask = 1 << index;
    }
    Ok((roots, masks, k))
}

impl AlgebraWork<'_, '_, '_> {
    pub(super) fn sign(
        &mut self,
        table: &RadicalTable<'_>,
        roots: &[&RationalRef<'_, '_>],
    ) -> Result<Ordering> {
        let mut storage = FieldStorage {
            slots: self.sign.each_mut().map(RationalSlot::reborrow),
            arithmetic: self.ops.workspace.reborrow(),
        };
        table.sign(roots, &mut storage, self.ops.cancel)
    }
}
