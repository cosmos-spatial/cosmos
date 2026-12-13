//! 从已签发的原图恢复闭包边界与每个开区间唯一可能的内极小位置。

use super::{RouteDomain, RouteFeasible, RouteParameter, RoutePiece, RoutePosition, locate, visit};
use super::optimum_view::{View, constant};
use crate::error::{rejected, require};
use crate::segment_profile::{ClearancePoint, feasible::circular_order};
use crate::segment_profile::circular_nearest::directions::{Frame, delta, dot};
use core::cmp::Ordering::{Greater, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{Parameter, RouteTrial};

/// @brief 依原可行域给出候选。每个切点只评估一次，开界仅参与下确界。
/// @pre i 依线性单元递增，remaining 指向尚未越过的真段，words 独占并覆盖线弧参数比较。路径和条件不可变。
/// @post 全周径向点须经当前片两端严格夹住。常值开段复用左端的几何值。
/// @complexity 每个单元常数次精确比较，错误或取消终止本次生成。
pub(super) fn trial<T, C>(
    set: &RouteFeasible<'_, T, C>, q: Point, i: usize, remaining: &mut &[u64],
    words: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<Option<RouteTrial<ClearancePoint>>> {
    let profile = set.profile;
    let j = i / 2;
    let k = profile.get(j).ok_or_else(rejected)?;
    // 保留可能以前一单元结尾的段。被排除的切点只要紧邻真段，就属于闭包。
    let id = i as u64;
    let low = id.saturating_sub(1);
    while !remaining.is_empty() && remaining[1] < low { *remaining = &remaining[2..]; }
    let feasible = remaining.len() >= 2 && remaining[0] <= id && id <= remaining[1];
    if !feasible {
        if i % 2 == 1 { return Ok(None); }
        let adjacent = !remaining.is_empty() && remaining[0] <= id + 1;
        let wraps = i == 0 && profile.domain == RouteDomain::Loop
            && set.runs.as_slice().last() == Some(&(profile.len() as u64 * 2 - 1));
        if !adjacent && !wraps { return Ok(None); }
    }
    let left = k.position();
    let piece = *profile.pieces.get(left.piece as usize).ok_or_else(rejected)?;
    let mut t = left.parameter;
    let mut constant_open = false;
    if i % 2 == 1 {
        constant_open = constant(piece, q);
        if !constant_open {
            let Some(inner) = visit::stationary(piece, q)? else { return Ok(None); };
            let pos = RoutePosition { piece: left.piece, parameter: inner };
            let end = profile.get(if j + 1 == profile.len() { 0 } else { j + 1 }).ok_or_else(rejected)?;
            let right = end.incoming().unwrap_or(end.position());
            if locate::compare(left, pos, words, cancel)? != Less
                || locate::compare(right, pos, words, cancel)? != Greater {
                return Ok(None);
            }
            t = inner;
        }
    }
    Ok(Some(RouteTrial { point: visit::point(piece, t)?, feasible, constant_open }))
}

/// @brief 在原片上核对完整的内极小候选，返回是否整片等距及严格落于本开段的单点。
/// @pre i 为奇数。端点从原图读取，参考点为 P0，借用同一受控比较区。
/// @post 两端导数验证投影存在性，圆图回到真实向量核对同向。端点不重复记为内点。
/// @complexity 常数次代数判号，不依赖候选入选与否。失败不返回局部结果。
pub(super) fn interior<T>(
    view: &View<'_, T>, i: usize, words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<(bool, Option<ClearancePoint>)> {
    let j = i / 2;
    let a = view.profile.get(j).ok_or_else(rejected)?.position();
    let piece = *view.profile.pieces.get(a.piece as usize).ok_or_else(rejected)?;
    let q = view.reference;
    let t = visit::stationary(piece, q)?;
    let xy = |p: Point| [p.x(), p.y()];
    match piece {
        RoutePiece::Line([x, y]) => {
            if x == y { return Ok((true, None)); }
            let v = delta(xy(y), xy(x));
            let start = dot(delta(xy(x), xy(q)), v);
            let end = dot(delta(xy(y), xy(q)), v);
            if start >= 0 || end <= 0 {
                require(t.is_none())?;
                return Ok((false, None));
            }
            let Some(RouteParameter::Line(line)) = t else { return Err(rejected()); };
            require(line.0 == Parameter::ratio(-start, end - start))?;
        }
        _ => {
            let source = visit::circular(piece)?;
            let frame = Frame::new(source)?;
            let ray = delta(xy(q), frame.center);
            if ray == [0, 0] { return Ok((true, None)); }
            let Some(RouteParameter::Circular(arc)) = t else { return Err(rejected()); };
            circular_order::verify_ray(source, frame, q, ray, arc, words, cancel)?;
        }
    }
    let pos = RoutePosition { piece: a.piece, parameter: t.ok_or_else(rejected)? };
    let k = view.profile.get((j + 1) % view.profile.len()).ok_or_else(rejected)?;
    let b = k.incoming().unwrap_or(k.position());
    let inside = locate::compare(pos, a, words, cancel)? == Greater
        && locate::compare(pos, b, words, cancel)? == Less;
    Ok((false, if inside { Some(visit::point(piece, pos.parameter)?) } else { None }))
}
