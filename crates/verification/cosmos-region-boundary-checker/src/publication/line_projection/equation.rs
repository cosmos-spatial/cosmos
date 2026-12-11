use super::{narrow, scalar::{Numbers, Scalar, Value}};
use crate::error::require;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot};

/// 独立签发使用冻结且已绑定的帧，派生平方范数只用于认证。
pub(super) struct Equation<'a, 'p> {
    pub(super) direction: [&'a RationalRef<'p, 'p>; 2],
    pub(super) norm2: RationalRef<'a, 'a>,
    pub(super) narrow: Option<[i128; 2]>,
    origin: [&'a RationalRef<'p, 'p>; 2],
}

impl<'a, 'p> Equation<'a, 'p> {
    pub(super) fn new(
        [ox, oy, dx, dy]: [&'a RationalRef<'p, 'p>; 4],
        raw: [RationalInputLimbs<'_>; 2], storage: FieldStorage<'a, 3>, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let FieldStorage { slots: [sum, x, y], mut arithmetic } = storage;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let xx = ops.mul(dx, dx, x)?;
        let yy = ops.mul(dy, dy, y)?;
        let norm2 = ops.add(&xx, &yy, sum)?;
        require(matches!(norm2.numerator().sign(), IntegerSign::Positive))?;
        let narrow = narrow::integer(raw[0]).zip(narrow::integer(raw[1])).map(|(x, y)| [x, y]);
        Ok(Self { direction: [dx, dy], norm2, narrow, origin: [ox, oy] })
    }

    /// @brief 从实际冻结的 t 和帧核算 s=d·(O+td) 的规范二次表示。
    /// 中心按两个世界坐标分别代入，根项乘正平方范数，保留原符号并把平方范数应用两次。
    /// @pre 原帧已经逐字绑定已检参数，工作区独占且与实际冻结载荷分离。
    /// @post 结果只借工作区输出分量，供相等和闭覆盖认证。
    /// @complexity O(K³) 位运算、O(K) 位暂存，K 为参与有理分量最大位长。
    pub(super) fn value<'o>(
        &self, input: Value<'_>, storage: FieldStorage<'o, 6>, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Scalar<'o>> {
        let parameter = numbers.scalar(input)?;
        parameter.quadratic(numbers)?;
        let FieldStorage { slots: [center, root, x, y, mut temp, mut local], mut arithmetic } = storage;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel: numbers.cancel };
        let [ox, oy] = self.origin;
        let [dx, dy] = self.direction;
        let tx = &parameter.center;
        let x = weighted_coordinate(ox, dx, tx, x, &mut temp, &mut local, &mut ops)?;
        let y = weighted_coordinate(oy, dy, tx, y, &mut temp, &mut local, &mut ops)?;
        let center = ops.add(&x, &y, center)?;
        let radical = parameter.radical.as_ref().map(|(branch, r)| {
            let shifted = ops.mul(r, &self.norm2, temp.reborrow())?;
            Ok((*branch, ops.mul(&shifted, &self.norm2, root)?))
        }).transpose()?;
        Ok(Scalar { center, radical })
    }
}

fn weighted_coordinate<'o>(
    origin: &RationalRef<'_, '_>, direction: &RationalRef<'_, '_>, t: &RationalRef<'_, '_>, out: RationalSlot<'o>,
    temp: &mut RationalSlot<'_>, local: &mut RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let delta = ops.mul(direction, t, temp.reborrow())?;
    let world = ops.add(origin, &delta, local.reborrow())?;
    ops.mul(direction, &world, out)
}
