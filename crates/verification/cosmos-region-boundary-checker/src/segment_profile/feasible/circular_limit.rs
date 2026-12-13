//! 解析圆行程的最优方向和相邻极限点。保留原时刻，尤其整周的两个同位端。

use super::{circular_objective::Circular, circular_order, domain::Domain, minimum::PointMinimum};
use super::super::circular_nearest::directions::{Frame, V, compare};
use crate::arc_profile::ArcClearanceParameter as Time;
use crate::error::{rejected, require};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::arc_profile::Exact;

/// 同一查询的原坐标与已验参考方向，不从候选分量反推原图。
#[derive(Clone, Copy)]
pub(super) struct Objective {
    pub(super) frame: Frame,
    pub(super) h: Point,
    pub(super) v: V,
    pub(super) ray: Time,
}

/// @brief 由左右下端核对全域二分，再由圆周的双向首遇性质给出全部闭包候选。
/// @pre 非空已验可行域，非圆心，ray 是整周唯一的同向出发坐标。cut 尚未核验。
/// @post 左分量内部最优时唯一命中，否则至多四个端点足够。比较失败不交付。
/// @complexity 常数次读取和实值比较，所有工作行只在本调用内有效。
pub(super) fn select<'a,S: Circular>(
    domain: Domain<'a,S>, objective: Objective, cut: usize, work: &mut Exact<'_, '_>,
) -> Result<PointMinimum<'a,S,3>> {
    let Objective { h,ray,.. } = objective;
    require(cut <= domain.len() && domain.len() != 0)?;
    let read = |i| domain.get(i).ok_or_else(rejected);
    let left = cut.checked_sub(1).map(read).transpose()?;
    let right = if cut < domain.len() { Some(read(cut)?) } else { None };
    if let Some(r) = right { require(compare(r.lower(),ray,work)? != Less)?; }
    if let Some(l) = left {
        require(compare(l.lower(),ray,work)? == Less)?;
        if compare(l.upper(),ray,work)? == Greater {
            return Ok(PointMinimum::circular(domain,h,ray,[Some(ray),None,None]));
        }
    }
    // 回绕时须保留首、末极限，原行程有两个同位时刻时也要分别核对包含性。
    let (first,last) = (read(0)?,read(domain.len()-1)?);
    let candidates = [
        Some((first.lower(),first.includes_lower())),
        left.map(|l| (l.upper(),l.includes_upper())),
        right.map(|r| (r.lower(),r.includes_lower())),
        Some((last.upper(),last.includes_upper())),
    ];
    let (limit,points) = rank(objective,candidates,work)?;
    Ok(PointMinimum::circular(domain,h,limit,points))
}

fn rank(
    objective: Objective, candidates: [Option<(Time,bool)>;4], work: &mut Exact<'_, '_>,
) -> Result<(Time,[Option<Time>;3])> {
    let mut ordered: [Option<(Time,bool)>;4] = [None;4];
    let mut len = 0usize;
    for (t,closed) in candidates.into_iter().flatten() {
        if let Some(i) = len.checked_sub(1) {
            let (prev,hit) = ordered[i].ok_or_else(rejected)?;
            match compare(prev,t,work)? {
                Greater => return Err(rejected()),
                Equal => {
                    ordered[i] = Some((prev,hit || closed));
                    continue;
                }
                Less => {}
            }
        }
        ordered[len] = Some((t,closed));
        len += 1;
    }
    let mut best = None;
    let mut points = [None;3];
    let mut count = 0;
    for (t,closed) in ordered.into_iter().flatten() {
        if let Some(earlier) = best {
            match circular_order::distance(objective.frame,objective.v,earlier,t,work)? {
                Less => continue,
                Equal => {}
                Greater => {
                    points = [None;3];
                    count = 0;
                    best = Some(t);
                }
            }
        } else { best = Some(t); }
        // 等投影直线与圆至多有两个几何交点，其中一个可同时为出发与返回。
        if closed {
            *points.get_mut(count).ok_or_else(rejected)? = Some(t);
            count += 1;
        }
    }
    Ok((best.ok_or_else(rejected)?,points))
}
