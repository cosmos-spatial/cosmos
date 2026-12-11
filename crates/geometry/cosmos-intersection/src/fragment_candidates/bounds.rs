use super::{
    arc_bounds,
    bound_source::BoundSource,
    capacity::FragmentCandidateCapacity,
};
use crate::{
    ContourClosure, ContourInput, PointInput, PrimitiveFragment,
    overlap_preflight::{invalid, observe},
    qualified_source::{QualifiedContours, QualifiedFragment, QualifiedFragmentSlice, check_contours, check_flat_fragments},
    segment_order::lexical,
    segment_workspace::comparison,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{QuadraticBranch, QuadraticComparisonCapacity, RadicalRef, compare_radical};
use core::cmp::Ordering;

/// 包围盒暂存槽，保存本次输入索引和盒界来源。它不借用输入或幅值。
/// 全部使用前缀先由本次调用初始化，任何已结束批次的索引均失效。
#[derive(Clone, Copy, Default)]
pub struct FragmentBoundsSlot {
    contour: usize,
    fragment: usize,
    bounds: FragmentBoundsSources,
    pub(super) y_rank: [usize; 2],
}

impl FragmentBoundsSlot {
    pub(super) fn coordinate<'a, 'n, 'd>(
        &self,
        contours: &[ContourInput<'a, 'n, 'd>],
        axis: usize,
        side: usize,
    ) -> Result<RadicalRef<'a, 'n, 'd>> {
        let fragment = contours[self.contour].fragments[self.fragment];
        self.fragment_coordinate(fragment, axis, side)
    }

    pub(super) fn fragment_coordinate<'a, 'n, 'd>(
        &self,
        fragment: PrimitiveFragment<'a, 'n, 'd>,
        axis: usize,
        side: usize,
    ) -> Result<RadicalRef<'a, 'n, 'd>> {
        self.bounds.coordinate(fragment, axis, side)
    }
}

/// 单次扫描中由原片段精确推导的四个盒端来源。只存来源选择，不拥有幅值。
#[derive(Clone, Copy, Default)]
pub struct FragmentBoundsSources([[BoundSource; 2]; 2]);

impl FragmentBoundsSources {
    /// 重借构建本记录的同一片段的指定盒端，横纵轴和两侧均按 0、1 编号。
    /// 必须按构建时的原片段编号读取。O(1)，不重算轴极值或比较端点。
    fn coordinate<'a, 'n, 'd>(
        &self,
        fragment: PrimitiveFragment<'a, 'n, 'd>,
        axis: usize,
        side: usize,
    ) -> Result<RadicalRef<'a, 'n, 'd>> {
        coordinate(fragment, self.0[axis][side], axis, side)
    }

    /// 按 X 低、X 高、Y 低、Y 高顺序，各用两位编码一个来源。
    pub fn packed(self) -> u8 {
        let [[xl, xh], [yl, yh]] = self.0;
        xl as u8 | (xh as u8) << 2 | (yl as u8) << 4 | (yh as u8) << 6
    }

    /// 从同一原片段的缓存编码重借指定盒端。O(1)，不复算盒端。
    pub fn packed_coordinate<'a, 'n, 'd>(
        packed: u8,
        fragment: PrimitiveFragment<'a, 'n, 'd>,
        axis: usize,
        side: usize,
    ) -> Result<RadicalRef<'a, 'n, 'd>> {
        if axis > 1 || side > 1 { return Err(invalid()); }
        let source = match (packed >> (axis * 4 + side * 2)) & 3 {
            0 => BoundSource::Start,
            1 => BoundSource::End,
            2 => BoundSource::AxisExtremum,
            _ => return Err(invalid()),
        };
        coordinate(fragment, source, axis, side)
    }
}

fn coordinate<'a, 'n, 'd>(
    fragment: PrimitiveFragment<'a, 'n, 'd>,
    source: BoundSource,
    axis: usize,
    side: usize,
) -> Result<RadicalRef<'a, 'n, 'd>> {
        let point = match source {
            BoundSource::Start => endpoints(fragment)[0],
            BoundSource::End => endpoints(fragment)[1],
            BoundSource::AxisExtremum => {
                let PrimitiveFragment::Arc { circle, .. } = fragment else {
                    return Err(invalid());
                };
                let center = [circle.h, circle.k][axis];
                let branch = [QuadraticBranch::Negative, QuadraticBranch::Positive][side];
                return RadicalRef::new(center, branch, circle.radius_squared);
            }
        };
        Ok([point.x, point.y][axis].into())
}

/// 单个已核实闭片段的精确轴投影来源。
pub(crate) fn fragment_bounds(
    fragment: PrimitiveFragment<'_, '_, '_>,
    workspace: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<FragmentBoundsSources> {
    let mut geometry = Geometry { workspace, capacity, cancel };
    fragment_axes(fragment, &mut geometry)
}

fn fragment_axes(fragment: PrimitiveFragment<'_, '_, '_>, geometry: &mut Geometry<'_, '_>) -> Result<FragmentBoundsSources> {
    let [first, second] = endpoints(fragment);
    let mut axes = [
        ordered(first.x.into(), second.x.into(), geometry)?,
        ordered(first.y.into(), second.y.into(), geometry)?,
    ];
    if let PrimitiveFragment::Arc { circle, direction, .. } = fragment {
        arc_bounds::extend(&mut axes, [first, second], circle, direction, geometry)?;
    }
    Ok(FragmentBoundsSources(axes))
}

pub(crate) struct Geometry<'w, 'c> {
    pub(crate) workspace: &'w mut [u32],
    pub(crate) capacity: &'c QuadraticComparisonCapacity,
    pub(crate) cancel: CancellationToken<'c>,
}

impl Geometry<'_, '_> {
    pub(super) fn compare(
        &mut self,
        left: RadicalRef<'_, '_, '_>,
        right: RadicalRef<'_, '_, '_>,
    ) -> Result<Ordering> {
        compare_radical(
            left,
            right,
            comparison(self.workspace, self.capacity),
            self.capacity,
            self.cancel,
        )
    }

    /// 在原工作区预检后按精确坐标排序闭盒端点。
    pub(super) fn compare_bound(
        &mut self, left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>,
    ) -> Result<Ordering> {
        cosmos_numeric::compare_bound_radical(left, right, comparison(self.workspace, self.capacity), self.capacity, self.cancel)
    }

    fn connected(
        &mut self,
        first: PointInput<'_, '_, '_>,
        second: PointInput<'_, '_, '_>,
    ) -> Result<()> {
        if lexical(first, second, self.workspace, self.capacity, self.cancel)? != Ordering::Equal {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        Ok(())
    }

    /// 按有向原始顺序核验非空轮廓。每片段通过资格及前序连接核验后才交给使用者。
    /// 闭合末首在返回成功前核验。每片段执行固定次数精确运算，复用同一幅值区。
    pub(crate) fn visit_contour<'a, 'n, 'd>(
        &mut self,
        input: &ContourInput<'a, 'n, 'd>,
        [h, e]: [u64; 2],
        mut visit: impl FnMut(usize, QualifiedFragment<'a, 'n, 'd>, &mut Self) -> Result<()>,
    ) -> Result<()> {
        let first = input.fragments.first().ok_or_else(|| Error::new(ErrorCode::ContractMismatch))?;
        let [start, _] = endpoints(*first);
        let mut previous = None;
        for (index, &fragment) in input.fragments.iter().enumerate() {
            let fragment = QualifiedFragment::check(fragment, [h, e], self.workspace, self.capacity, self.cancel)?;
            let [first, second] = endpoints(fragment.fragment());
            if let Some(point) = previous {
                self.connected(point, first)?;
            }
            previous = Some(second);
            visit(index, fragment, self)?;
        }
        if input.closure == ContourClosure::Closed {
            self.connected(previous.ok_or_else(invalid)?, start)?;
        }
        Ok(())
    }
}

pub(crate) fn validate_contour(
    input: &ContourInput<'_, '_, '_>,
    component_bits: [u64; 2],
    workspace: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    Geometry { workspace, capacity, cancel }.visit_contour(input, component_bits, |_, _, _| Ok(()))
}

/// 按原始出现顺序构造包围盒，含零宽或零高。即使无配对也检查各片段及轮廓连接。
/// 每片段固定次精确运算，O(N L³) 时间和 O(L) 位独占幅值。比较时才借原分量。
pub(super) fn collect_bounds<'b, 'a, 'n, 'd>(
    contours: &'b [ContourInput<'a, 'n, 'd>],
    slots: &mut [FragmentBoundsSlot],
    workspace: &mut [u32],
    capacity: &FragmentCandidateCapacity,
    cancel: CancellationToken<'_>,
) -> Result<QualifiedContours<'b, 'a, 'n, 'd>> {
    let mut geometry = Geometry { workspace, capacity: &capacity.comparison, cancel };
    check_contours(contours, slots.len(), [capacity.h, capacity.e], &mut geometry,
        |index, contour, position, fragment, geometry| {
            slots[index] = FragmentBoundsSlot {
                contour, fragment: position, bounds: fragment_axes(fragment.fragment(), geometry)?,
                y_rank: [0; 2],
            };
            Ok(())
        },
    )
}

/// 同批平坦片段无轮廓连接要求。每片资格完整核验，闭盒从同一个值派生。
pub(super) fn collect_fragment_bounds<'b, 'a, 'n, 'd>(
    fragments: &'b [PrimitiveFragment<'a, 'n, 'd>],
    slots: &mut [FragmentBoundsSlot],
    geometry: &mut Geometry<'_, '_>,
    limits: [u64; 2],
) -> Result<QualifiedFragmentSlice<'b, 'a, 'n, 'd>> {
    check_flat_fragments(fragments, limits, geometry, |index, fragment, geometry| {
        slots[index] = FragmentBoundsSlot {
            bounds: fragment_axes(fragment, geometry)?,
            ..FragmentBoundsSlot::default()
        };
        Ok(())
    })
}

fn endpoints<'a, 'n, 'd>(fragment: PrimitiveFragment<'a, 'n, 'd>) -> [PointInput<'a, 'n, 'd>; 2] {
    match fragment {
        PrimitiveFragment::Segment { endpoints, .. } | PrimitiveFragment::Arc { endpoints, .. } => {
            endpoints
        }
    }
}

fn ordered(
    left: RadicalRef<'_, '_, '_>,
    right: RadicalRef<'_, '_, '_>,
    geometry: &mut Geometry<'_, '_>,
) -> Result<[BoundSource; 2]> {
    use BoundSource::{End, Start};
    if geometry.compare(left, right)? == Ordering::Greater {
        Ok([End, Start])
    } else {
        Ok([Start, End])
    }
}
