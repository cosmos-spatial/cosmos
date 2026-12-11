use super::{Contour, ProfileSide, Projection};
use crate::{storage::observe, window_clip::ClipRational as Q};
use cosmos_foundation::{CancellationToken, Result};

/// 成品在开投影间隔内的两条或四条真实源边。
#[derive(Clone, Copy)]
pub struct Band {
    pub range: [Q; 2],
    pub axis: Q,
    pub outer: ProfileSide,
    pub inner: Option<ProfileSide>,
}

pub struct SourcePair<'a> {
    pub range: [Q; 2],
    pub axis: Q,
    shells: [Contour; 2],
    holes: [&'a [Contour]; 2],
}

/// @brief 归并已严格分离的壳投影，只访问两侧有相交开投影的壳。
/// @pre 两侧的壳、孔已通过逐侧投影隔离与覆盖检查。
/// @post 每对壳恰访问一次。可能相交的非同轴输入由通用路径处理。
/// @complexity S 个壳的归并 O(S)，K 对共享投影的回调及每对孔的二分首定位另计。
pub fn visit_pairs(
    [a, b]: [Projection<'_>; 2], cancel: CancellationToken<'_>,
    mut visit: impl FnMut(SourcePair<'_>) -> Result<bool>,
) -> Result<bool> {
    let (mut i, mut j) = (0, 0);
    while let (Some(&left), Some(&right)) = (a.shells.get(i), b.shells.get(j)) {
        observe(cancel)?;
        let low = left.range[0].max(right.range[0]);
        let high = left.range[1].min(right.range[1]);
        if low < high {
            if left.axis != right.axis { return Ok(false); }
            let pair = SourcePair { range: [low, high], axis: left.axis, shells: [left, right], holes: [a.holes, b.holes] };
            if !visit(pair)? { return Ok(false); }
        }
        if left.range[1] <= right.range[1] { i += 1; }
        if right.range[1] <= left.range[1] { j += 1; }
    }
    Ok(true)
}

impl SourcePair<'_> {
    /// @brief 生成仅由原边投影端点决定的粗区间。区间内每色各有一个壳及至多一个孔。
    /// @complexity Q 个相交投影片的归并 O(Q+log(H+1))，H 为全部孔数，无成对枚举。
    fn visit_source_pieces(
        &self, cancel: CancellationToken<'_>,
        mut visit: impl FnMut([Q; 2], [[Option<ProfileSide>; 2]; 2]) -> Result<bool>,
    ) -> Result<bool> {
        let [mut lo, end] = self.range;
        let mut index = self.holes.map(|holes| holes.partition_point(|hole| hole.range[1] <= lo));
        while lo < end {
            observe(cancel)?;
            let (mut sides, mut hi) = ([[None; 2]; 2], end);
            for input in 0..2 {
                let (shell, next) = self.shells[input].at(lo);
                sides[input][0] = Some(shell);
                hi = hi.min(next);
                let holes = self.holes[input];
                if holes.get(index[input]).is_some_and(|h| h.range[1] <= lo) { index[input] += 1; }
                if let Some(hole) = holes.get(index[input]) {
                    if hole.range[0] <= lo {
                        sides[input][1] = Some(hole.left);
                        hi = hi.min(hole.range[1]);
                    } else {
                        hi = hi.min(hole.range[0]);
                    }
                }
            }
            if !(lo < hi && visit([lo, hi], sides)?) { return Ok(false); }
            lo = hi;
        }
        Ok(true)
    }

    /// @brief 仅插入异色边界的精确等高事件；间隔内求外包络最小值、孔包络最大值。
    /// @post 每个产出的开区间都有正高度材料。缺少能力、退化或受检算术溢出返回 false。
    /// @complexity 每个粗区间固定次数定宽求根和比较，按实际划分区间数产出。
    pub fn visit_bands(
        &self, cancel: CancellationToken<'_>, mut visit: impl FnMut(Band) -> Result<()>,
    ) -> Result<bool> {
        self.visit_source_pieces(cancel, |range, sides| {
            let Some(mut cuts) = Cuts::new(range, sides, self.axis) else { return Ok(false); };
            for row in cuts.sorted().windows(2) {
                observe(cancel)?;
                let [lo, hi] = [row[0], row[1]];
                let Some(band) = select([lo, hi], sides, self.axis) else { return Ok(false); };
                if let Some(band) = band { visit(band)?; }
            }
            Ok(true)
        })
    }
}

struct Cuts {
    values: [Q; 10],
    len: usize,
}

impl Cuts {
    fn new([lo, hi]: [Q; 2], [a, b]: [[Option<ProfileSide>; 2]; 2], axis: Q) -> Option<Self> {
        let mut result = Self { values: [lo; 10], len: 2 };
        result.values[1] = hi;
        for left in a.into_iter().flatten() {
            for right in b.into_iter().flatten() {
                for root in left.top.roots(right.top, axis, [lo, hi])?.into_iter().flatten() {
                    result.values[result.len] = root;
                    result.len += 1;
                }
            }
        }
        Some(result)
    }

    fn sorted(self: &mut Self) -> &[Q] {
        let values = &mut self.values[..self.len];
        values.sort_unstable();
        let mut count = 1;
        for i in 1..values.len() {
            if values[i] != values[count - 1] {
                values[count] = values[i];
                count += 1;
            }
        }
        &values[..count]
    }
}

fn select([lo, hi]: [Q; 2], [[a, ah], [b, bh]]: [[Option<ProfileSide>; 2]; 2], axis: Q) -> Option<Option<Band>> {
    let mid = lo.add(hi.sub(lo)?.div(Q::new(2, 1)?)?)?;
    let (a, b) = (a?, b?);
    // 检查所有用于区间证明的高度在定宽域内，包括最终不保留的源边。
    // Checker 的端点/驻点充分性证明和候选选择使用相同的显式数值资格。
    let curves = [Some(a), Some(b), ah, bh];
    for side in curves.into_iter().flatten() {
        side.upper_height(axis, lo)?;
        side.upper_height(axis, hi)?;
        side.upper_height(axis, mid)?;
    }
    let (sa, sb) = (a.upper_height(axis, mid)?, b.upper_height(axis, mid)?);
    let (height, outer) = if sa < sb { (sa, a) } else { (sb, b) };
    let (mut floor, mut inner) = (Q::ZERO, None);
    for side in [ah, bh].into_iter().flatten() {
        let value = side.upper_height(axis, mid)?;
        if value > floor { (floor, inner) = (value, Some(side)); }
    }
    Some((height > floor).then_some(Band { range: [lo, hi], axis, outer, inner }))
}
