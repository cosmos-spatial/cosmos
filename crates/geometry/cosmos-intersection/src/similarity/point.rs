use super::parameter::RationalSimilarity;
use crate::{
    ExactCoordinate, ExactPoint, PointInput, overlap_preflight::observe,
    point_components::decompose, point_formula::encode_radical,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, RationalSlot};

impl RationalSimilarity<'_, '_, '_> {
    /// 计算点的精确像，并以两枚规范坐标回写。输出依次为 x 中心、x 根内数、
    /// y 中心、y 根内数；有理分支的根内数槽可以空置。
    /// 原点的 x/y 必须共享域，输出的非零根项为 sign(v')√(d v'²)。
    /// d 正非平方且 v' 为非零有理数时，d v'² 仍正非平方。反射只改变系数。
    /// K 为输入最大规范分量位长，保守 O(K³) 位时间，O(K) 位暂存，无分配。
    /// 失败不交付部分坐标，已初始化独占区可脏，原始输入及其借用保持。
    pub fn point_image<'o>(
        &self,
        point: PointInput<'_, '_, '_>,
        output: [[RationalSlot<'o>; 2]; 2],
        storage: &mut FieldStorage<'_, 6>,
        cancel: CancellationToken<'_>,
    ) -> Result<ExactPoint<'o>> {
        observe(cancel)?;
        let [factor, ratio, p, q, sum, square] = &mut storage.slots;
        let mut ops = FieldArithmetic {
            workspace: &mut storage.arithmetic,
            cancel,
        };
        let source = decompose(point, factor.reborrow(), ratio.reborrow(), &mut ops)?;
        let mut axis = |index, [center_out, radical_out]: [RationalSlot<'o>; 2]| {
            let linear = self.linear(index, source.center, sum.reborrow(), [p, q], &mut ops)?;
            let center = ops.add(&linear, self.translation[index], center_out)?;
            let mut radical = None;
            if let Some(d) = source.radicand {
                let [x, y] = &source.coefficients;
                let coefficient = self.linear(index, [x, y], sum.reborrow(), [p, q], &mut ops)?;
                radical =
                    encode_radical(d, &coefficient, radical_out, square.reborrow(), &mut ops)?;
            }
            Ok(ExactCoordinate { center, radical })
        };
        let [x, y] = output;
        Ok(ExactPoint {
            x: axis(0, x)?,
            y: axis(1, y)?,
        })
    }
}
