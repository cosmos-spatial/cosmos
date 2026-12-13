//! 由凸性和相邻分量直接核销垂足与分界下标。不重跑二分，也不采信生成端的最优声明。

use super::{FeasibleNearest, domain::Domain, super::ClearanceParameter};
use crate::error::{rejected, require};
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{Exact, Parameter, Projection};

/// @brief 在原端点的凸组合上核对平方距离导数。内点为零，两端用朝内方向。
/// @pre 已验 P0。先核对真实分母和凸组合权，即使错误候选也不使乘法越界。
/// @post 唯一截断投影返回原分子与真实分母。静止或不合符号的证据被拒。
/// @complexity 定宽 O(1)。凸组合坐标差再点乘方向的绝对值不超过 6.4×10^37。
pub(super) fn verify_projection(
    [a,b]: [Point;2], h: Point, candidate: Projection,
) -> Result<ClearanceParameter> {
    let Projection { n,q,.. } = candidate;
    let axis = |a: i32,b: i32,h: i32| {
        let (a,b,h) = (i128::from(a),i128::from(b),i128::from(h));
        (b-a,a-h,b-h)
    };
    let axes = [axis(a.x(),b.x(),h.x()),axis(a.y(),b.y(),h.y())];
    let [(x,..),(y,..)] = axes;
    require(q == x*x + y*y && q > 0 && (0..=q).contains(&n))?;
    let derivative = axes.into_iter().map(|(d,u,v)| d*((q-n)*u+n*v)).sum::<i128>();
    require(match derivative.cmp(&0) {
        Less => n == q,
        Greater => n == 0,
        Equal => true,
    })?;
    Ok(ClearanceParameter(Parameter::ratio(n,q)))
}

/// @brief 从一次核对后的分界直接求闭包最优点，再按原端点包含性筛选。
/// @pre 非静止非空域，每一分量已核对。下端严格递增，两段间可以只缺一个点。
/// @post 只读真实相邻项。开界若严格更近，不得用较远闭界冒充可达解。
/// @complexity 常数次实值比较，独占同一受控字区。候选错误或比较失败不发布。
pub(super) fn select<'a>(
    domain: Domain<'a>, h: Point, candidate: Projection, work: &mut Exact<'_, '_>,
) -> Result<FeasibleNearest<'a>> {
    let path = domain.path();
    let p = verify_projection(path,h,candidate)?;
    let Projection { cut,n,q } = candidate;
    require(cut <= domain.len())?;
    let left = cut.checked_sub(1).map(|i| domain.get(i).ok_or_else(rejected)).transpose()?;
    let right = if cut < domain.len() { Some(domain.get(cut).ok_or_else(rejected)?) } else { None };
    if let Some(r) = right { require(work.compare(r.lower().0,p.0)? != Less)?; }
    if let Some(l) = left {
        require(work.compare(l.lower().0,p.0)? == Less)?;
        if work.compare(l.upper().0,p.0)? == Greater {
            return Ok(FeasibleNearest::limits(domain,h,(p,true),None));
        }
    }
    let left = left.map(|l| (l.upper(),l.includes_upper()));
    let right = right.map(|r| (r.lower(),r.includes_lower()));
    let (first,second) = match (left,right) {
        (Some(l),Some(r)) => match work.midpoint(l.0.0,r.0.0,n,q)? {
            Greater => (l,None),
            Less => (r,None),
            // 两个极大分量共享同一端时必定都是开端，不可能交付两个相同单点。
            Equal => (l,Some(r)),
        },
        (Some(one),None) | (None,Some(one)) => (one,None),
        (None,None) => return Err(rejected()),
    };
    Ok(FeasibleNearest::limits(domain,h,first,second))
}
