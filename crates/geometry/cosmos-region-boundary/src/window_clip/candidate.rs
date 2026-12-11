//! 水平窗口资格、候选构造和稳定编号。

use super::{ClipPoint, ClipRational as Q, WindowCandidate, WindowCapSlot, WindowCarrier, WindowCounts, WindowRegionView,
    segment_root, source::{Bounds, low_start, rectangle, simple}, upper_arc_roots};
use crate::storage::{capacity_error, invariant_error, observe};
use cosmos_foundation::{CancellationToken, Result};

pub struct WindowPlan<'a, S> {
    rectangle_input: usize,
    bounds: Bounds,
    source: &'a S,
    chord_source: usize,
    source_edges: usize,
    start: usize,
    caps: usize,
    triangles: usize,
}

/// @brief 从两个规范输出的只读视图寻找完整横截上帽，核对精确计算的资格。
/// @note 允许帽序在原规范游走起点处回绕。其他曲边、重叠投影、退化或定宽不足返回 None。
/// @complexity N 为源边数，时间 O(N)，额外空间 O(1)。此阶段不分配。
pub fn plan_window_clip<'a, S: WindowRegionView>(inputs: [&'a S; 2], cancel: CancellationToken<'_>) -> Result<Option<WindowPlan<'a, S>>> {
    for rectangle_input in 0..2 {
        observe(cancel)?;
        let Some((bounds, chord_source)) = rectangle(inputs[rectangle_input])? else { continue; };
        let source = inputs[1 - rectangle_input];
        if !simple(source) { continue; }
        let Some(start) = low_start(source, bounds.cut, cancel)? else { continue; };
        let source_edges = source.counts().edges;
        let mut plan = WindowPlan { rectangle_input, bounds, chord_source, source, source_edges, start, caps: 0, triangles: 0 };
        let mut first_right = None;
        let mut previous_left = None;
        let mut wrapped = false;
        let mut rightmost = start;
        let mut caps = 0;
        let mut triangles = 0;
        let qualified = plan.visit(start, cancel, |position, [left, right], cap| {
            if let Some(previous) = previous_left {
                if previous < right {
                    if wrapped { return Ok(false); }
                    wrapped = true;
                    rightmost = position;
                }
            } else {
                first_right = Some(right);
                rightmost = position;
            }
            previous_left = Some(left);
            caps += 1;
            triangles += usize::from(cap.peak.is_some());
            Ok(true)
        })?;
        if qualified && caps != 0 && (!wrapped || previous_left >= first_right) {
            (plan.start, plan.caps, plan.triangles) = (rightmost, caps, triangles);
            return Ok(Some(plan));
        }
    }
    observe(cancel)?;
    Ok(None)
}

impl<S: WindowRegionView> WindowPlan<'_, S> {
    pub fn rectangle_input(&self) -> usize { self.rectangle_input }

    pub fn counts(&self) -> Result<WindowCounts> {
        let boundaries = self.caps.checked_mul(2).and_then(|n| n.checked_add(self.triangles)).ok_or_else(capacity_error)?;
        let components = self.caps.checked_add(1).ok_or_else(capacity_error)?;
        Ok(WindowCounts { points: boundaries, edges: boundaries, walks: self.caps, components })
    }

    /// 帽槽数与逆映射暂存槽数，由调用方在同一账目下独占预留。
    pub fn scratch_counts(&self) -> [usize; 2] { [self.caps, self.source_edges] }

    /// @brief 继承源稳定边次序，为每个帽分配字典序点号和上边号。
    /// @pre 两段独占已初始化暂存与 `scratch_counts` 相符，所有源仍由原视图不可变借用。
    /// @post 候选拥有相互一致的稳定点、边、游走、分量和源载体引用，供独立检查。
    /// @complexity N 为源边数，M 为成品边数。时间及受控空间 O(N+M)，无额外分配。
    pub fn build<'w>(&self, caps: &'w mut [WindowCapSlot], ranks: &'w mut [usize], cancel: CancellationToken<'_>) -> Result<WindowCandidate<'w>> {
        if [caps.len(), ranks.len()] != self.scratch_counts() { return Err(invariant_error()); }
        for rank in ranks.iter_mut() {
            observe(cancel)?;
            *rank = usize::MAX;
        }
        let counts = self.counts()?;
        let mut point_end = counts.points;
        let mut position = 0usize;
        let valid = self.visit(self.start, cancel, |_, _, mut cap| {
            let count = cap.upper_count();
            point_end = point_end.checked_sub(count + 1).ok_or_else(invariant_error)?;
            cap.left_point = point_end;
            for side in 0..count {
                let slot = ranks.get_mut(cap.source[side]).ok_or_else(invariant_error)?;
                if *slot != usize::MAX { return Err(invariant_error()); }
                *slot = position.checked_mul(2).and_then(|x| x.checked_add(side)).ok_or_else(capacity_error)?;
            }
            *caps.get_mut(position).ok_or_else(invariant_error)? = cap;
            position += 1;
            Ok(true)
        })?;
        if !valid || point_end != 0 || position != caps.len() { return Err(invariant_error()); }
        let mut used = 0;
        // 跨帽的同载体上边按严格分离的 x 区间保序，同帽的两斜边斜率异号。
        // 将源稳定号表原地紧缩为成品稳定上边号的逆映射，写端始终不越过读端。
        for index in 0..ranks.len() {
            observe(cancel)?;
            let slot = ranks[index];
            if slot != usize::MAX {
                caps[slot / 2].upper[slot % 2] = self.caps + used;
                ranks[used] = slot;
                used += 1;
            }
        }
        if self.caps + used != counts.edges { return Err(invariant_error()); }
        Ok(WindowCandidate { caps, order: &ranks[..used], cut: self.bounds.cut,
            rectangle_input: self.rectangle_input, chord_source: self.chord_source })
    }

    fn visit(&self, start: usize, cancel: CancellationToken<'_>, mut cap: impl FnMut(usize, [Q; 2], WindowCapSlot) -> Result<bool>) -> Result<bool> {
        let count = self.source_edges;
        let mut done = 0;
        while done < count {
            observe(cancel)?;
            let position = (start + done) % count;
            let Some((id, [right, next], carrier)) = self.edge(position)? else { return Ok(false); };
            let cut = self.bounds.cut;
            if right[1] >= cut || !self.bounds.contains(right) || !self.bounds.contains(next) { return Ok(false); }
            done += 1;
            let (left, peak, roots, sources) = match carrier {
                WindowCarrier::Arc { circle: Some(circle), counterclockwise: true } => {
                    let Some(roots) = upper_arc_roots([right, next], circle, cut, self.bounds.top) else { return Ok(false); };
                    (next, None, roots, [id, usize::MAX])
                }
                WindowCarrier::Segment { .. } if next[1] < cut => continue,
                WindowCarrier::Segment { coefficients_fit: true } => {
                    if done == count { return Ok(false); }
                    let Some((second, [_, left], WindowCarrier::Segment { coefficients_fit: true })) = self.edge((position + 1) % count)? else { return Ok(false); };
                    if !self.bounds.contains(left) || !(left[0] < next[0] && next[0] < right[0]) { return Ok(false); }
                    let (Some(left_root), Some(right_root)) = (segment_root(left, next, cut), segment_root(right, next, cut)) else { return Ok(false); };
                    done += 1;
                    (left, Some(next), [left_root, right_root], [id, second])
                }
                _ => return Ok(false),
            };
            if !cap(position, [left[0], right[0]], WindowCapSlot { roots, peak, source: sources, upper: [usize::MAX; 2], left_point: 0 })? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn edge(&self, position: usize) -> Result<Option<(usize, [ClipPoint; 2], WindowCarrier)>> {
        let id = self.source.walk_edge(position)?;
        let edge = self.source.edge(id)?;
        let [a, b] = edge.endpoints;
        let (Some(a), Some(b)) = (self.source.point(a)?, self.source.point(b)?) else { return Ok(None); };
        Ok(Some((id, [a, b], edge.carrier)))
    }
}
