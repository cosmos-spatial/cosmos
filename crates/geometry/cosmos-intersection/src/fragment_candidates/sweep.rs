use super::{
    bounds::{FragmentBoundsSlot, Geometry},
    capacity::overflow,
    tree::{clear, overlapping, set},
};
use crate::{
    EventCandidatePair, event_merge::sort::try_sort, overlap_preflight::observe,
};
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_numeric::RadicalRef;

/// X 低端先查询后登记，高端删除；等坐标低端排在所有高端前。
/// Y 使用相同闭端并列规则，秩严格从一开始，每个低端有独立活动状态。
/// 因此闭盒相交对在较晚 X 低端恰好报告一次，毋需对输出另外排序或去重。
pub(super) fn sweep(
    boxes: &[FragmentBoundsSlot],
    [y, x]: [&[usize]; 2],
    tree: &mut [usize],
    cancel: CancellationToken<'_>,
    mut emit: impl FnMut(usize, EventCandidatePair) -> Result<()>,
) -> Result<usize> {
    visit_ranked_closed_boxes(
        [y, x], |source| boxes[source].y_rank, tree, cancel, |index, pair| emit(index, pair),
    )
}

/// @brief 从已排定的闭盒端点编号枚举完整候选。低端先于同值高端。
/// @pre x、y 各为完全相同的两倍片段数的端点排列，端点 2i 和 2i+1 对应低端及高端。
/// y_range(i) 是该片从 1 开始的两个 y 端点秩。tree 为叶数覆盖全部秩的完全二叉树。
/// @complexity N 为片段数，K 为实际闭盒相交对数。O((N+K)log(N+1)) 次索引操作。
/// 不分配，保留闭盒边、角及单点投影接触，逐树访问观察取消。
pub fn visit_ranked_closed_boxes(
    [y, x]: [&[usize]; 2],
    y_range: impl Fn(usize) -> [usize; 2],
    tree: &mut [usize],
    cancel: CancellationToken<'_>,
    mut emit: impl FnMut(usize, EventCandidatePair) -> Result<()>,
) -> Result<usize> {
    observe(cancel)?;
    if x.len()!=y.len() || x.len()%2!=0 || (x.len()>0 && (!tree.len().is_power_of_two() || tree.len()/2<x.len())) {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    clear(tree, cancel)?;

    let mut count = 0usize;
    for &event in x.iter() {
        observe(cancel)?;
        let source = event / 2;
        if event>=x.len() {return Err(Error::new(ErrorCode::ContractMismatch));}
        let [lower, upper] = y_range(source);
        if lower==0 || upper<lower || upper>y.len() {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        if event % 2 == 0 {
            overlapping(tree, [lower, upper], cancel, |leaf| {
                let endpoint = *y.get(leaf).ok_or_else(|| Error::new(ErrorCode::ContractMismatch))?;
                if endpoint>=y.len() {return Err(Error::new(ErrorCode::ContractMismatch));}
                let other = endpoint / 2;
                emit(count, [source.min(other), source.max(other)])?;
                count = count.checked_add(1).ok_or_else(overflow)?;
                Ok(())
            })?;
            set(tree, lower, upper);
        } else {
            set(tree, lower, 0);
        }
    }
    Ok(count)
}

/// 两个轴共用闭端比较，秩从一开始以区分树中表示未活动的零。
pub(super) fn rank_endpoints<'s, 'a, 'n: 'a, 'd: 'a>(
    boxes: &mut [FragmentBoundsSlot],
    indices: &'s mut [usize],
    geometry: &mut Geometry<'_, '_>,
    coordinate: impl Fn(&FragmentBoundsSlot, usize, usize, usize) -> Result<RadicalRef<'a, 'n, 'd>>,
) -> Result<(&'s [usize], &'s [usize])> {
    let (y, x) = indices.split_at_mut(indices.len() / 2);
    order_endpoints(y, geometry, |source, side| coordinate(&boxes[source], source, 1, side))?;
    for (index, &event) in y.iter().enumerate() {
        observe(geometry.cancel)?;
        boxes[event / 2].y_rank[event % 2] = index + 1;
    }
    order_endpoints(x, geometry, |source, side| coordinate(&boxes[source], source, 0, side))?;
    Ok((y, x))
}

fn order_endpoints<'a, 'n: 'a, 'd: 'a>(
    ends: &mut [usize],
    geometry: &mut Geometry<'_, '_>,
    coordinate: impl Fn(usize, usize) -> Result<RadicalRef<'a, 'n, 'd>>,
) -> Result<()> {
    for (index, end) in ends.iter_mut().enumerate() {
        observe(geometry.cancel)?;
        *end = index;
    }
    try_sort(ends, |&first, &second| {
        let first_side = first % 2;
        let second_side = second % 2;
        let order = geometry.compare_bound(
            coordinate(first / 2, first_side)?,
            coordinate(second / 2, second_side)?,
        )?;
        Ok(order
            .then_with(|| first_side.cmp(&second_side))
            .then_with(|| first.cmp(&second)))
    })
}
