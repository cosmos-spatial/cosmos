use super::{Curve, ProfileSide};
use crate::{storage::observe, window_clip::{ClipPoint, ClipRational as Q}};
use cosmos_foundation::{CancellationToken, Result};

/// 从不可变已发布目录借出的窄域游走边。边所属游走及左右材料由调用方核对。
#[derive(Clone, Copy)]
pub struct DirectedEdge {
    pub source: [usize; 2],
    pub curve: Curve,
    pub endpoints: [ClipPoint; 2],
    pub clockwise: bool,
}

/// 圆或圆头壳的同轴二侧投影。壳和孔分别保存，所有槽由本次调用供给。
#[derive(Clone, Copy)]
pub struct Contour {
    pub range: [Q; 2],
    pub axis: Q,
    pub joins: [Q; 2],
    pub left: ProfileSide,
    pub middle: Option<ProfileSide>,
    pub right: ProfileSide,
}

impl Contour {
    pub(super) fn at(self, x: Q) -> (ProfileSide, Q) {
        match self.middle {
            Some(_) if x < self.joins[0] => (self.left, self.joins[0]),
            Some(middle) if x < self.joins[1] => (middle, self.joins[1]),
            _ => (self.right, self.range[1]),
        }
    }
}

/// @brief 从有向解析边识别圆游走或横轴圆头壳。
/// @pre 边按发布闭游走方向有序、相邻端点精确相同，材料在左。
/// @post 每个开投影区间的顶底边互为轴反射。孔只允许完整顺时针圆。
/// @return 支持有理端点、圆心、半径和水平直线。未通过资格返回 None。
/// @complexity 单轮廓为具名圆或圆头几何，固定次数定宽运算，无分配。
pub fn recognize_contour(edges: &[DirectedEdge], hole: bool) -> Option<Contour> {
    if let [a, b] = edges {
        let Curve::Circle([h, axis, r2]) = a.curve else { return None; };
        if b.curve != a.curve || a.clockwise != hole || b.clockwise != hole { return None; }
        let r = r2.square_root()?;
        if r <= Q::ZERO { return None; }
        let range = [h.sub(r)?, h.add(r)?];
        let bounds = range.map(|x| [x, axis]);
        let (top, bottom) = if a.endpoints[0] == bounds[usize::from(!hole)] { (a, b) } else { (b, a) };
        if top.endpoints != [bounds[usize::from(!hole)], bounds[usize::from(hole)]]
            || bottom.endpoints != [top.endpoints[1], top.endpoints[0]] { return None; }
        let sides = represented(top, bottom);
        return Some(Contour { range, axis, joins: [h; 2], left: sides, right: sides, middle: None });
    }
    if hole || edges.len() != 4 { return None; }
    let start = edges.iter().position(|e| matches!(e.curve, Curve::Line(_)) && e.endpoints[0][0] < e.endpoints[1][0])?;
    let [bottom, right, top, left] = core::array::from_fn(|i| &edges[(start + i) % 4]);
    let (Curve::Circle([a, axis, r2]), Curve::Circle([b, other_axis, other_r2])) = (left.curve, right.curve) else { return None; };
    if axis != other_axis || r2 != other_r2 || left.clockwise || right.clockwise || a >= b { return None; }
    let r = r2.square_root()?;
    if r <= Q::ZERO { return None; }
    // 冻结弧复核显式识别载体两侧的横极值。两个未必入选的极值也须在定宽域内。
    a.add(r)?;
    b.sub(r)?;
    let lo = axis.sub(r)?;
    let hi = axis.add(r)?;
    if left.endpoints != [[a, hi], [a, lo]] || right.endpoints != [[b, lo], [b, hi]]
        || bottom.endpoints != [[a, lo], [b, lo]] || top.endpoints != [[b, hi], [a, hi]]
        || !horizontal(bottom.curve, lo) || !horizontal(top.curve, hi) { return None; }
    Some(Contour {
        range: [a.sub(r)?, b.add(r)?], axis, joins: [a, b],
        left: represented(left, left), right: represented(right, right), middle: Some(represented(top, bottom)),
    })
}

fn represented(top: &DirectedEdge, bottom: &DirectedEdge) -> ProfileSide {
    ProfileSide { top: top.curve, bottom: bottom.curve, top_source: top.source, bottom_source: bottom.source }
}

fn horizontal(curve: Curve, ordinate: Q) -> bool {
    let Curve::Line([a, b, c]) = curve else { return false; };
    // 对接既有稳定线键，只接受已归一且方向确定的整数水平线。
    a == Q::ZERO && b == Q::new(1, 1).expect("单位系数可表示") && c.parts()[1] == 1
        && Q::ZERO.sub(c) == Some(ordinate)
}

#[derive(Clone, Copy)]
pub struct Projection<'a> {
    pub shells: &'a [Contour],
    pub holes: &'a [Contour],
}

/// @brief 按真实投影顺序检查独立壳和孔。拒绝同侧重叠投影、共端和跨壳孔。
/// @pre 目录适配器已确认每一游走的材料方向及内外归属。
/// @complexity N 个游走，排序 O(N log N)，相邻隔离及包含核验 O(N)，额外空间 O(1)。
pub fn validate_projection(shells: &mut [Contour], holes: &mut [Contour], cancel: CancellationToken<'_>) -> Result<bool> {
    for list in [&mut *shells, &mut *holes] {
        cosmos_intersection::try_sort(list, |a, b| { observe(cancel)?; Ok(a.range[0].cmp(&b.range[0])) })?;
        for w in list.windows(2) {
            observe(cancel)?;
            if w[0].range[1] >= w[1].range[0] { return Ok(false); }
        }
    }
    let mut shell = 0;
    for hole in holes {
        observe(cancel)?;
        while shells.get(shell).is_some_and(|s| s.range[1] <= hole.range[0]) {
            observe(cancel)?;
            shell += 1;
        }
        if !shells.get(shell).is_some_and(|s| s.range[0] < hole.range[0] && hole.range[1] < s.range[1] && s.axis == hole.axis) {
            return Ok(false);
        }
    }
    Ok(true)
}
