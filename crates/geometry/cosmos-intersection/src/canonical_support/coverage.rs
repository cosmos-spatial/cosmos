use super::{capacity::overflow, result::CanonicalSupport};
use crate::{
    ArcDirection, FragmentIntersectionPoint, PointInput, PrimitiveFragment, RationalCircleInput,
    endpoint_check::{check_circle, check_line},
    event_merge::{carrier::compare_carriers, compare::Comparison, sort::try_sort},
    fragment_interval::view,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::quadratic_comparison_capacity;
use core::{alloc::Layout, cmp::Ordering};

/// 独立区间扫描的定长暂存槽；只保存本调用的原始/候选编号及端点事件。
#[derive(Clone, Copy, Default)]
pub struct SupportCoverageCutSlot {
    contour: Option<usize>,
    fragment: usize,
    endpoint: usize,
    start: bool,
    wraps: bool,
}

impl CanonicalSupport<'_, '_, '_, '_> {
    /// 对 N 个原始出现、K 条规范边，需要 2(N+K) 个独占扫描槽。遍历原轮廓长度。
    pub fn coverage_cut_slots(&self) -> Result<usize> {
        self.coverage_cut_layout(CancellationToken::empty())
    }

    fn coverage_cut_layout(&self, cancel: CancellationToken<'_>) -> Result<usize> {
        let mut count = self.edges.len();
        for contour in self.events.original_contours() {
            observe(cancel)?;
            count = count.checked_add(contour.fragments.len()).ok_or_else(overflow)?;
        }
        let count = count.checked_mul(2).ok_or_else(overflow)?;
        Layout::array::<SupportCoverageCutSlot>(count).map_err(|_| overflow())?;
        Ok(count)
    }

    pub fn coverage_workspace_layout(&self) -> Result<BufferLayout<u32>> {
        Ok(quadratic_comparison_capacity(self.point_bits)?.amplitude_layout())
    }

    /// @brief 从原始闭片段与候选闭片段的端点独立扫描同载体区间覆盖。
    /// 每个非零开间的原始覆盖为零时，候选覆盖也为零，否则候选覆盖恰为一。
    /// 闭区间的端点由非零相邻开间闭包补齐。圆周初值计入所有跨右切口区间。
    /// @pre 各槽独占且完整初始化，容量由本结果的覆盖布局接口给出。
    /// @post true 仅表示几何双向覆盖及同载体开间无重复。原始侧直接读取输入轮廓，
    /// 候选侧另检查端点在真实载体上，两侧均不读取原子边或覆盖映射。
    /// @complexity N 为原始出现数、K 为规范边数、L 为分量位许可。时间
    /// O((N+K) log(N+K+1) L³)，空间 O(N+K) 个控制槽与 O(L) 位幅值。
    /// @note 仅供库内候选核对。必要点、排序、来源和公开认证各有自己的合同。
    /// @thread_safety 独占工作区可在返回后复用，无分配或共享写状态。
    pub fn coverage_matches_input(
        &self,
        cuts: &mut [SupportCoverageCutSlot],
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        observe(cancel)?;
        let cuts = cuts.get_mut(..self.coverage_cut_layout(cancel)?).ok_or_else(invalid)?;
        let capacity = quadratic_comparison_capacity(self.point_bits)?;
        let workspace = workspace.get_mut(..capacity.amplitude_layout().capacity()).ok_or_else(invalid)?;
        let mut cmp = Comparison { workspace, capacity: &capacity, cancel };
        collect(self, cuts, &mut cmp)?;
        try_sort(cuts, |l, r| {
            observe(cancel)?;
            let order = carrier_order(self, *l, *r, &mut cmp)?;
            if order != Ordering::Equal {
                return Ok(order);
            }
            position_order(self, *l, *r, &mut cmp)
        })?;
        let mut start = 0;
        while start < cuts.len() {
            observe(cancel)?;
            let mut end = start + 1;
            while end < cuts.len() && carrier_order(self, cuts[start], cuts[end], &mut cmp)? == Ordering::Equal {
                observe(cancel)?;
                end += 1;
            }
            if !scan_carrier(self, &cuts[start..end], &mut cmp)? {
                return Ok(false);
            }
            start = end;
        }
        observe(cancel)?;
        Ok(true)
    }
}

fn collect(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    cuts: &mut [SupportCoverageCutSlot],
    cmp: &mut Comparison<'_, '_>,
) -> Result<()> {
    let mut cuts = cuts.chunks_exact_mut(2);
    for (contour, input) in support.events.original_contours().iter().enumerate() {
        observe(cmp.cancel)?;
        for (index, &primitive) in input.fragments.iter().enumerate() {
            observe(cmp.cancel)?;
            let mut ends = [0, 1].map(|endpoint| SupportCoverageCutSlot {
                contour: Some(contour), fragment: index, endpoint, start: false, wraps: false,
            });
            match primitive {
                PrimitiveFragment::Arc { direction: ArcDirection::Clockwise, .. } => ends.swap(0, 1),
                PrimitiveFragment::Segment { .. }
                    if position_order(support, ends[0], ends[1], cmp)? == Ordering::Greater => ends.swap(0, 1),
                _ => {}
            }
            put(support, ends, cuts.next().ok_or_else(invalid)?, cmp)?;
        }
    }
    for edge in support.edges {
        observe(cmp.cancel)?;
        let ends = edge.endpoints.map(|endpoint| SupportCoverageCutSlot {
            contour: None, fragment: edge.carrier, endpoint, start: false, wraps: false,
        });
        for cut in ends {
            check_candidate_endpoint(support, cut, cmp)?;
        }
        put(support, ends, cuts.next().ok_or_else(invalid)?, cmp)?;
    }
    Ok(())
}

fn put(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    [mut start, end]: [SupportCoverageCutSlot; 2],
    output: &mut [SupportCoverageCutSlot],
    cmp: &mut Comparison<'_, '_>,
) -> Result<()> {
    start.start = true;
    match position_order(support, start, end, cmp)? {
        Ordering::Greater if circle(support, start)?.is_some() => start.wraps = true,
        Ordering::Greater | Ordering::Equal => return Err(invalid()),
        Ordering::Less => {}
    }
    output.copy_from_slice(&[start, end]);
    Ok(())
}

fn carrier_order(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    l: SupportCoverageCutSlot,
    r: SupportCoverageCutSlot,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    if (l.contour, l.fragment) == (r.contour, r.fragment) {
        return Ok(Ordering::Equal);
    }
    compare_carriers(
        fragment(support, l)?,
        fragment(support, r)?,
        cmp,
    )
}

fn position_order(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    l: SupportCoverageCutSlot,
    r: SupportCoverageCutSlot,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    cmp.points(endpoint(support, l)?, endpoint(support, r)?, circle(support, l)?)
}

fn endpoint<'s, 'a, 'n, 'd>(
    support: &'s CanonicalSupport<'_, 'a, 'n, 'd>,
    cut: SupportCoverageCutSlot,
) -> Result<FragmentIntersectionPoint<'s, 's, 'a, 'n, 'd>> {
    if cut.contour.is_none() {
        return support.point(cut.endpoint).ok_or_else(invalid);
    }
    let endpoints = match fragment(support, cut)? {
        PrimitiveFragment::Arc { endpoints, .. } | PrimitiveFragment::Segment { endpoints, .. } => endpoints,
    };
    Ok(FragmentIntersectionPoint::Input(endpoints[cut.endpoint]))
}

fn circle<'a, 'n, 'd>(
    support: &CanonicalSupport<'_, 'a, 'n, 'd>,
    cut: SupportCoverageCutSlot,
) -> Result<Option<RationalCircleInput<'a, 'n, 'd>>> {
    Ok(match fragment(support, cut)? {
        PrimitiveFragment::Arc { circle, .. } => Some(circle),
        PrimitiveFragment::Segment { .. } => None,
    })
}

fn fragment<'a, 'n, 'd>(
    support: &CanonicalSupport<'_, 'a, 'n, 'd>,
    cut: SupportCoverageCutSlot,
) -> Result<PrimitiveFragment<'a, 'n, 'd>> {
    match cut.contour {
        Some(i) => support.events.original_contours().get(i)
            .and_then(|input| input.fragments.get(cut.fragment)).copied().ok_or_else(invalid),
        None => support.events.source_fragment(cut.fragment).ok_or_else(invalid),
    }
}

fn check_candidate_endpoint(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    cut: SupportCoverageCutSlot,
    cmp: &mut Comparison<'_, '_>,
) -> Result<()> {
    let (x, y);
    let point = match endpoint(support, cut)? {
        FragmentIntersectionPoint::Input(point) => point,
        FragmentIntersectionPoint::Constructed(point) => {
            x = view(point.x(), cmp.workspace, cmp.capacity, cmp.cancel)?;
            y = view(point.y(), cmp.workspace, cmp.capacity, cmp.cancel)?;
            PointInput { x: &x, y: &y }
        }
    };
    match fragment(support, cut)? {
        PrimitiveFragment::Segment { line, .. } => check_line(point, &line, cmp.workspace, cmp.capacity, cmp.cancel),
        PrimitiveFragment::Arc { circle, .. } => check_circle(point, &circle, cmp.workspace, cmp.capacity, cmp.cancel),
    }
}

/// 同点事件整组处理，只在相邻不同点之间检查覆盖，避免依赖同点排序。
fn scan_carrier(
    support: &CanonicalSupport<'_, '_, '_, '_>,
    cuts: &[SupportCoverageCutSlot],
    cmp: &mut Comparison<'_, '_>,
) -> Result<bool> {
    let mut active = [0usize; 2];
    for cut in cuts {
        observe(cmp.cancel)?;
        if cut.wraps {
            active[usize::from(cut.contour.is_none())] += 1;
        }
    }
    let initial = active;
    let mut index = 0;
    while index < cuts.len() {
        observe(cmp.cancel)?;
        if active[1] != usize::from(active[0] != 0) {
            return Ok(false);
        }
        let first = cuts[index];
        loop {
            observe(cmp.cancel)?;
            let cut = cuts[index];
            let count = &mut active[usize::from(cut.contour.is_none())];
            if cut.start {
                *count += 1;
            } else {
                *count = count.checked_sub(1).ok_or_else(invalid)?;
            }
            index += 1;
            if index == cuts.len() || position_order(support, first, cuts[index], cmp)? != Ordering::Equal {
                break;
            }
        }
    }
    if active != initial {
        return Err(invalid());
    }
    Ok(true)
}
