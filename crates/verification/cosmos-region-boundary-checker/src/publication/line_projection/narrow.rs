use super::scalar::Value;
use cosmos_intersection::{ArcDirection, FragmentInputLimbs, RationalInputLimbs};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_region_boundary::window_clip::{ClipRational, ClipX};
use core::cmp::Ordering::{self, Equal, Greater, Less};

pub(super) fn integer(input: RationalInputLimbs<'_>) -> Option<i128> {
    if input.denominator != [1] { return None; }
    signed(input.sign, input.numerator)
}

fn magnitude(words: &[u32]) -> Option<u64> {
    match words {
        [] => Some(0),
        [low] => Some(u64::from(*low)),
        [low, high] => Some(u64::from(*low) + (u64::from(*high) << 32)),
        _ => None,
    }
}

fn signed(sign: IntegerSign, words: &[u32]) -> Option<i128> {
    let value = i128::from(magnitude(words)?);
    Some(if matches!(sign, IntegerSign::Negative) { -value } else { value })
}

pub(super) fn rational(input: RationalInputLimbs<'_>) -> Option<ClipRational> {
    if input.numerator.last() == Some(&0) || input.denominator.last() == Some(&0)
        || matches!(input.sign, IntegerSign::Zero) != input.numerator.is_empty()
    {
        return None;
    }
    let n = signed(input.sign, input.numerator)?;
    let d = i128::from(magnitude(input.denominator)?);
    let value = ClipRational::new(n, d)?;
    (value.parts().map(i128::from) == [n, d]).then_some(value)
}

pub(super) fn coordinate(value: Value<'_>) -> Option<ClipX> {
    let center = rational(value.center)?;
    let radical = match value.radical {
        Some((branch, root)) => Some((branch, rational(root)?)),
        None => None,
    };
    Some(ClipX { center, radical })
}

/// 由实际规范幅值一次取得精确值的整数包络。重叠包络不裁决次序。
/// 成功包络取整用欧氏商，可用于负中心及负根项。宽值只退出缓存，不缩短结果幅值。
pub(super) fn cached_bounds(value: Value<'_>) -> [i32; 2] {
    compute_bounds(value).unwrap_or([1, 0])
}

fn compute_bounds(value: Value<'_>) -> Option<[i32; 2]> {
    let p = signed(value.center.sign, value.center.numerator)?;
    let d = i128::from(magnitude(value.center.denominator)?);
    let mut lo = p.checked_div_euclid(d)?;
    let mut hi = lo + i128::from(p.rem_euclid(d) != 0);
    if let Some((branch, r)) = value.radical {
        let a = magnitude(r.numerator)?;
        let b = magnitude(r.denominator)?;
        // floor(√(a/b)) 与整数商的下整平方根相同。规范根项非有理。
        let root = i128::from(a.checked_div(b)?.isqrt());
        match branch {
            QuadraticBranch::Negative => { lo -= root + 1; hi -= root; }
            QuadraticBranch::Positive => { lo += root; hi += root + 1; }
        }
    }
    Some([i32::try_from(lo).ok()?, i32::try_from(hi).ok()?])
}

pub(super) fn compare_cached([a, b]: [i32; 2], [c, d]: [i32; 2]) -> Option<Ordering> {
    if b < a || d < c { return None; }
    if a == b && c == d { return Some(a.cmp(&c)); }
    if b < c { return Some(Less); }
    if d < a { return Some(Greater); }
    None
}

/// 严格整数外包足以比较分离多数的根式。相同中心及相同根项使用符号和平方直判。
/// 包络无法区分时返回通用精确数值路径。
pub(super) fn compare(a: Value<'_>, b: Value<'_>) -> Option<Ordering> {
    let [a, b] = [coordinate(a)?, coordinate(b)?];
    let same_root = match (a.radical, b.radical) {
        (None, None) => true,
        (Some((s, a)), Some((t, b))) => s as u8 == t as u8 && a == b,
        _ => false,
    };
    if same_root { return Some(a.center.cmp(&b.center)); }
    if a.center == b.center {
        let order = match (a.radical, b.radical) {
            (Some((s, a)), Some((t, b))) if s as u8 == t as u8 => {
                if matches!(s, QuadraticBranch::Negative) { b.cmp(&a) } else { a.cmp(&b) }
            }
            (Some((QuadraticBranch::Negative, _)), _) | (_, Some((QuadraticBranch::Positive, _))) => Less,
            _ => Greater,
        };
        return Some(order);
    }
    let [a_lo, a_hi] = bounds(a)?;
    let [b_lo, b_hi] = bounds(b)?;
    if a_hi <= b_lo { return Some(Less); }
    if a_lo >= b_hi { return Some(Greater); }
    None
}

fn bounds(value: ClipX) -> Option<[ClipRational; 2]> {
    let Some((branch, root)) = value.radical else { return Some([value.center; 2]); };
    let [n, d] = root.parts();
    let r = ((n / d) as u64).isqrt() as i128;
    let [lo, hi] = match branch { QuadraticBranch::Positive => [r, r + 1], QuadraticBranch::Negative => [-r - 1, -r] };
    Some([value.center.add(ClipRational::new(lo, 1)?)?, value.center.add(ClipRational::new(hi, 1)?)?])
}

pub(super) fn dot([a, b]: [i128; 2], [x, y]: [i128; 2]) -> Option<i128> {
    a.checked_mul(x)?.checked_add(b.checked_mul(y)?)
}

fn cross([a, b]: [i128; 2], [x, y]: [i128; 2]) -> Option<i128> {
    a.checked_mul(y)?.checked_sub(b.checked_mul(x)?)
}

pub(super) fn fragment(input: &FragmentInputLimbs<'_>, d: [i128; 2]) -> Option<[ClipX; 2]> {
    let point = |[x, y]: [Value<'_>; 2]| {
        (x.radical.is_none() && y.radical.is_none()).then_some([integer(x.center)?, integer(y.center)?])
    };
    let [a, b] = input.endpoints;
    let [a, b] = [point(a)?, point(b)?];
    let [sa, sb] = [dot(a, d)?, dot(b, d)?];
    let [lo, hi] = [sa.min(sb), sa.max(sb)].map(|p| ClipRational::new(p, 1));
    let [mut lo, mut hi] = [ClipX::rational(lo?), ClipX::rational(hi?)];
    if let Some(direction) = input.arc_direction {
        let [h, k, rho] = input.coefficients;
        let [h, k] = [integer(h)?, integer(k)?];
        let center = ClipRational::new(dot([h, k], d)?, 1)?;
        let scale = ClipRational::new(dot(d, d)?, 1)?;
        let radius = rational(rho)?.mul(scale)?;
        let mut v = [[a[0] - h, a[1] - k], [b[0] - h, b[1] - k]];
        if matches!(direction, ArcDirection::Clockwise) {
            v.swap(0, 1);
        }
        let [a, b] = v;
        let turn = cross(a, b)?.cmp(&0);
        let has_lo = between(a, b, [-d[0], -d[1]], turn)?;
        let has_hi = between(a, b, d, turn)?;
        if has_lo { lo = ClipX::root(center, radius, QuadraticBranch::Negative)?; }
        if has_hi { hi = ClipX::root(center, radius, QuadraticBranch::Positive)?; }
    }
    Some([lo, hi])
}

fn between(a: [i128; 2], b: [i128; 2], ray: [i128; 2], turn: Ordering) -> Option<bool> {
    let first = cross(a, ray)? >= 0;
    let second = cross(ray, b)? >= 0;
    Some(match turn {
        Greater => first && second,
        Less => first || second,
        Equal => first,
    })
}

pub(super) struct SmallValue {
    center: SmallRational,
    radical: Option<(QuadraticBranch, SmallRational)>,
}

impl From<ClipX> for SmallValue {
    fn from(value: ClipX) -> Self {
        Self { center: SmallRational::new(value.center), radical: value.radical.map(|(s, b)| (s, SmallRational::new(b))) }
    }
}

impl SmallValue {
    pub(super) fn input(&self) -> Value<'_> {
        Value { center: self.center.input(), radical: self.radical.as_ref().map(|(s, b)| (*s, b.input())) }
    }
}

struct SmallRational {
    sign: IntegerSign,
    numerator: [u32; 2],
    denominator: [u32; 2],
}

impl SmallRational {
    fn new(value: ClipRational) -> Self {
        let [n, d] = value.parts();
        let sign = match n.cmp(&0) { Less => IntegerSign::Negative, Equal => IntegerSign::Zero, Greater => IntegerSign::Positive };
        let [numerator, denominator] = [n.unsigned_abs(), d as u64].map(|n| [n as u32, (n >> 32) as u32]);
        Self { sign, numerator, denominator }
    }

    fn input(&self) -> RationalInputLimbs<'_> {
        fn len(words: &[u32; 2]) -> usize {
            if words[1] != 0 { 2 } else { usize::from(words[0] != 0) }
        }
        RationalInputLimbs { sign: self.sign, numerator: &self.numerator[..len(&self.numerator)], denominator: &self.denominator[..len(&self.denominator)] }
    }
}
