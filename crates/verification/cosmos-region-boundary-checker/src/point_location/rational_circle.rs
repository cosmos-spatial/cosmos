use super::{
    RegionPointLocation,
    circle_boxes::{Box2, IndexedCircle, morton},
    native::{QUERY_LIMIT, complementary_edges, magnitude},
};
use crate::{PublishedRegion, PublishedRegionGeometry, RegionRational};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection::Clockwise;
use cosmos_numeric::IntegerSign;

/// 同一正公分母乘圆心与半径。准入保证整个 P0 查询域的坐标差及闭盒可表示。
#[derive(Clone, Copy)]
pub(super) struct RationalCircle {
    scale: i64,
    center: [i64; 2],
    radius: i64,
}

impl IndexedCircle for RationalCircle {
    /// @brief 识别完整的有理圆心、有理正半径圆游走。
    /// @pre 冻结载体系数既约，调用者只读同一已签发区域。端点可以是任意已签发的精确坐标。
    /// @return 两条原弧同向同支撑且端点互反时尝试定长表示。任一准入超限时返回 `None`。
    /// @complexity 两次目录读取、三分母求最小公倍数，求余次数 O(log D)，D 为最大分母。
    fn from_walk(region: &PublishedRegion, id: usize) -> Result<Option<Self>> {
        use PublishedRegionGeometry::Arc;
        let Some([a, b]) = complementary_edges(region, id)? else { return Ok(None); };
        let Arc { h, k, radius_squared, direction } = a.geometry else { return Ok(None); };
        let Arc { h: u, k: v, radius_squared: s, direction: other } = b.geometry else { return Ok(None); };
        if matches!(direction, Clockwise) != matches!(other, Clockwise)
            || !equal_bounded::<2>(h, u)
            || !equal_bounded::<2>(k, v)
            || !equal_bounded::<4>(radius_squared, s)
        {
            return Ok(None);
        }
        Ok(Self::qualified([h, k], radius_squared))
    }

    /// 排序键只影响遍历次序。实际闭盒不裁剪，远在 P0 查询域外的支撑也按原值处理。
    fn key(self) -> u64 {
        morton(self.center.map(|p| p.div_euclid(self.scale).clamp(-QUERY_LIMIT, QUERY_LIMIT) as i32))
    }

    /// 双倍坐标下的向外整取闭盒，负坐标同样按真下界、上界取整。
    fn bounds(self) -> Box2 {
        let scale = i128::from(self.scale);
        let lower = |p: i64| {
            let endpoint = 2 * (i128::from(p) - i128::from(self.radius));
            endpoint.div_euclid(scale) as i64
        };
        let upper = |p: i64| {
            let endpoint = 2 * (i128::from(p) + i128::from(self.radius));
            (endpoint.div_euclid(scale) + i128::from(endpoint.rem_euclid(scale) != 0)) as i64
        };
        [self.center.map(lower), self.center.map(upper)]
    }

    /// 公分母只消去除法。两项差各至多 `i64::MAX`，其平方和严格小于 `i128::MAX`。
    fn location(self, point: [i32; 2]) -> RegionPointLocation {
        let [dx, dy] = core::array::from_fn(|i| i128::from(i64::from(point[i]) * self.scale - self.center[i]));
        let radius = i128::from(self.radius);
        match (dx * dx + dy * dy).cmp(&(radius * radius)) {
            core::cmp::Ordering::Less => RegionPointLocation::Interior,
            core::cmp::Ordering::Equal => RegionPointLocation::Boundary,
            core::cmp::Ordering::Greater => RegionPointLocation::Exterior,
        }
    }
}

impl RationalCircle {
    fn qualified([h, k]: [RegionRational<'_>; 2], squared: RegionRational<'_>) -> Option<Self> {
        if !matches!(squared.sign(), IntegerSign::Positive) { return None; }
        let [hn, hd] = limbs(h)?;
        let [kn, kd] = limbs(k)?;
        let [r, rd] = [square_root(squared.numerator_limbs())?, square_root(squared.denominator_limbs())?];
        let scale = lcm(lcm(hd, kd)?, rd)?;
        let signed_scale = i64::try_from(scale).ok()?;
        let scaled_limit = signed_scale.checked_mul(QUERY_LIMIT)?;
        let scaled = |n: u64, d: u64| n.checked_mul(scale / d).and_then(|n| i64::try_from(n).ok());
        let abs_center = [scaled(hn, hd)?, scaled(kn, kd)?];
        let radius = scaled(r, rd)?;
        // 线性差的最大绝对值出现在 P0 轴域端点。双倍闭盒的两端也各在 i64 内。
        let farthest = abs_center[0].max(abs_center[1]);
        scaled_limit.checked_add(farthest)?;
        let outer = 2 * (i128::from(farthest) + i128::from(radius));
        if outer > i128::from(i64::MAX) * i128::from(scale) { return None; }
        let center = core::array::from_fn(|i| {
            if matches!([h, k][i].sign(), IntegerSign::Negative) { -abs_center[i] } else { abs_center[i] }
        });
        Some(Self { scale: signed_scale, center, radius })
    }
}

/// 先以切片长度排除宽系数，确保一个取消检查点内只比较固定数量的字。
fn equal_bounded<const WORDS: usize>(a: RegionRational<'_>, b: RegionRational<'_>) -> bool {
    let [an, ad] = [a.numerator_limbs(), a.denominator_limbs()];
    let [bn, bd] = [b.numerator_limbs(), b.denominator_limbs()];
    [an, ad, bn, bd].into_iter().all(|words| words.len() <= WORDS)
        && core::mem::discriminant(&a.sign()) == core::mem::discriminant(&b.sign())
        && an == bn && ad == bd
}

fn limbs(value: RegionRational<'_>) -> Option<[u64; 2]> {
    let d = magnitude(value.denominator_limbs())?;
    if d == 0 { return None; }
    Some([magnitude(value.numerator_limbs())?, d])
}

/// 原始平方最多四个字，若其准确平方根超过 u64，则不能构造定长圆。
fn square_root(words: &[u32]) -> Option<u64> {
    if let Some(square) = magnitude(words) {
        let root = square.isqrt();
        return (root > 0 && root * root == square).then_some(root);
    }
    if words.len() > 4 { return None; }
    let square = words.iter().rev().fold(0u128, |value, word| (value << 32) | u128::from(*word));
    let root = square.isqrt();
    (root > 0 && root * root == square).then_some(u64::try_from(root).ok()?)
}

fn lcm(a: u64, b: u64) -> Option<u64> {
    if a == b || b == 1 { return Some(a); }
    let (mut x, mut y) = (a, b);
    while y != 0 { (x, y) = (y, x % y); }
    (a / x).checked_mul(b)
}

pub(super) fn control_bytes() -> u64 {
    core::mem::size_of::<(
        [crate::PublishedRegionEdge<'_>; 4], [RegionRational<'_>; 12], [RationalCircle; 6],
        [[u64; 2]; 8], [i128; 16], [i64; 12],
    )>() as u64
}
