use crate::{
    CanonicalCarrier, ContourInput, FragmentBoundsSources, FragmentIntersectionPoint, PointInput, PrimitiveFragment, RationalCircleInput,
    RefinedPointView, SourceDirection,
    arrangement_rotation::{affine::AFFINE_SLOTS, germ::{self, Germ}},
    endpoint_check::point_membership,
    event_merge::{carrier::compare_carrier_values, compare::Comparison},
    fragment_interval::view,
    pair_component::RefinedPointValues,
    segment_order::{circular, circular_radicals, lexical, scalar},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, QuadraticRef, RadicalRef, compare_radical};
use core::cmp::Ordering;

/// 库内检查共享的精确底层谓词。工作区借用独占，成功值没有发布资格。
pub struct SupportPredicates<'w, 'c>(Comparison<'w, 'c>);

impl<'w, 'c> SupportPredicates<'w, 'c> {
    pub fn new(workspace: &'w mut [u32], capacity: &'c QuadraticComparisonCapacity, cancel: CancellationToken<'c>) -> Result<Self> {
        let required = capacity.amplitude_layout().capacity();
        let workspace = workspace.get_mut(..required).ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        Ok(Self(Comparison { workspace, capacity, cancel }))
    }

    /// 在现有独占区的前缀上临时采用另一比较许可。短区按新建比较器的合同拒绝。
    /// 调用方须保证这段借用内的实际操作数满足该许可。O(1)，无分配。
    pub fn reborrow_with_capacity<'s>(
        &'s mut self,
        capacity: &'s QuadraticComparisonCapacity,
    ) -> Result<SupportPredicates<'s, 's>> {
        SupportPredicates::new(self.0.workspace, capacity, self.0.cancel)
    }

    /// 精确点字典序，或已验证同圆点从右极值开始的逆时针周序。O(L³)，工作 O(L) 位。
    pub fn points(&mut self, left: PointInput<'_, '_, '_>, right: PointInput<'_, '_, '_>, circle: Option<RationalCircleInput<'_, '_, '_>>) -> Result<Ordering> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        match circle {
            Some(circle) => circular(left, right, circle.h, circle.k, workspace, capacity, *cancel),
            None => lexical(left, right, workspace, capacity, *cancel),
        }
    }

    /// 比较原始或构造点的真实坐标，先横后纵，允许独立批次和不同二次域。
    /// 两点采用相同坐标系与单位，且两侧的全部有理分量均在比较许可 L 内。
    /// 原分量直接形成比较根式，使用独占比较暂存，无须再次分类正根内数。
    /// O(L³) 时间、O(L) 位工作区，数值及取消错误原传。
    pub fn refined_points(
        &mut self,
        left: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        right: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    ) -> Result<Ordering> {
        let x = self.scalars(left.radical(0)?, right.radical(0)?)?;
        if x != Ordering::Equal { return Ok(x); }
        self.scalars(left.radical(1)?, right.radical(1)?)
    }

    /// 已检同圆原始点或构造点从右极值开始的精确逆时针周序。
    /// 比较许可覆盖圆载体及两点的有理分量，时间 O(L³)，独占暂存 O(L) 位。
    pub fn refined_circle_points(
        &mut self,
        left: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        right: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        circle: RationalCircleInput<'_, '_, '_>,
    ) -> Result<Ordering> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        circular_radicals(
            [left.radical(0)?, left.radical(1)?], [right.radical(0)?, right.radical(1)?],
            circle.h, circle.k, workspace, capacity, *cancel,
        )
    }

    /// 同圆点按指定起点的单圈逆时针次序比较。先比较是否位于原切口到指定起点之间。
    /// O(L³) 时间、O(L) 独占比较位，数值分量只借同批点。
    pub fn refined_circle_after(
        &mut self,
        origin: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        left: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        right: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        circle: RationalCircleInput<'_, '_, '_>,
    ) -> Result<Ordering> {
        let l = self.refined_circle_points(left, origin, circle)? == Ordering::Less;
        let r = self.refined_circle_points(right, origin, circle)? == Ordering::Less;
        if l != r { return Ok(l.cmp(&r)); }
        self.refined_circle_points(left, right, circle)
    }

    /// 为仍要求二次域资格的载体、切向或交点构造重借同一个点。
    /// 原输入已有资格。构造点使用已有规范有理分量，按二次类型入口复核根分类。
    /// O(L²) 时间、O(L) 独占工作位，视图只借原点，可以立即复用工作区。
    pub fn refined_point_view<'s>(&mut self, point: &'s FragmentIntersectionPoint<'_, '_, '_, '_, '_>) -> Result<RefinedPointView<'s>> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        Ok(RefinedPointView(match point {
            FragmentIntersectionPoint::Input(point) => RefinedPointValues::Borrowed(*point),
            FragmentIntersectionPoint::Constructed(point) => RefinedPointValues::Constructed([
                view(point.x(), workspace, capacity, *cancel)?,
                view(point.y(), workspace, capacity, *cancel)?,
            ]),
        }))
    }

    /// 核对原端点或构造点的真实载体归属，顺序复用独占比较暂存。
    /// 输入点保留已有受检分量，构造点只借同一事件中的精确数。O(L³) 时间、O(L) 位工作区。
    pub fn refined_point_membership(
        &mut self, point: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>, carrier: CanonicalCarrier<'_, '_, '_>,
    ) -> Result<bool> {
        self.0.with_point(point, |point, cmp| point_membership(point, carrier, cmp.workspace, cmp.capacity, cmp.cancel))
    }

    /// 已验证有理载体的精确几何顺序，允许重标度直线。O(L³)，工作 O(L) 位。
    pub fn carriers(&mut self, left: CanonicalCarrier<'_, '_, '_>, right: CanonicalCarrier<'_, '_, '_>) -> Result<Ordering> {
        compare_carrier_values(left, right, &mut self.0)
    }

    /// 核对坐标共享域与真实载体关系。不满足返回 false，执行错误原传。O(L³)，工作 O(L) 位。
    pub fn point_membership(&mut self, point: PointInput<'_, '_, '_>, carrier: CanonicalCarrier<'_, '_, '_>) -> Result<bool> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        point_membership(point, carrier, workspace, capacity, *cancel)
    }

    /// 单片段资格检查；输入许可及错误合同与单对查询一致。O(L³) 时间，O(L) 位工作区。
    pub fn validate_fragment(&mut self, fragment: PrimitiveFragment<'_, '_, '_>, carrier_bits: u64, endpoint_bits: u64) -> Result<()> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        crate::pair_query::validate_fragment(fragment, carrier_bits, endpoint_bits, workspace, capacity, *cancel)
    }

    /// @brief 核对每个片段的真实载体、非零端点、精确相邻连接和闭合末首。
    /// @pre 比较许可覆盖载体及端点的实际位长上界，依次由 `component_bits` 给出。
    /// @return 断开、假闭合及空轮廓返回 `ContractMismatch`，其余沿用单片段资格错误。
    /// @complexity N 为该轮廓的片段数，L 为许可位长。O(N L³) 时间，复用 O(L) 位独占工作区。
    /// @note 与闭盒候选共享输入核验。按精确线弧参数检查，开放轮廓没有隐含末首连接。
    pub fn validate_contour(&mut self, contour: &ContourInput<'_, '_, '_>, component_bits: [u64; 2]) -> Result<()> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        crate::fragment_candidates::bounds::validate_contour(contour, component_bits, workspace, capacity, *cancel)
    }

    /// 实际闭片段横、纵闭投影的四个来源，含位于闭弧上的轴极值。
    /// 前件是片段已通过资格核验。O(L³) 时间，独占工作区 O(L) 位，可逐边复用。
    pub fn fragment_bound_sources(&mut self, fragment: PrimitiveFragment<'_, '_, '_>) -> Result<FragmentBoundsSources> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        crate::fragment_candidates::bounds::fragment_bounds(fragment, workspace, capacity, *cancel)
    }

    /// 实际闭片段的横、纵闭投影，返回值只借原端点和载体。
    pub fn fragment_bounds<'a, 'n, 'd>(
        &mut self, fragment: PrimitiveFragment<'a, 'n, 'd>,
    ) -> Result<[[RadicalRef<'a, 'n, 'd>; 2]; 2]> {
        let packed = self.fragment_bound_sources(fragment)?.packed();
        let read = |axis, side| FragmentBoundsSources::packed_coordinate(packed, fragment, axis, side);
        Ok([[read(0, 0)?, read(0, 1)?], [read(1, 0)?, read(1, 1)?]])
    }

    /// 比较可能跨二次域的两个根式。O(L³) 时间，O(L) 位工作区。
    pub fn scalars(&mut self, left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>) -> Result<Ordering> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        compare_radical(left, right, crate::segment_workspace::comparison(workspace, capacity), capacity, *cancel)
    }

    /// 按本侧实际根式作精确比较，整数闭包络只裁决严格分离，复用本次独占工作区。
    pub fn bound_scalars(&mut self, left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>) -> Result<Ordering> {
        let Comparison { workspace, capacity, cancel } = &mut self.0;
        cosmos_numeric::compare_bound_radical(left, right, crate::segment_workspace::comparison(workspace, capacity), capacity, *cancel)
    }

    /// 单次分支比较需同时活跃的仿射幅值槽数。`bits` 覆盖其已规划的中间有理分量。
    pub fn germ_workspace_words(bits: u64) -> Result<usize> {
        NaturalCapacity::for_max_bits(bits)?.limb_capacity().checked_mul(AFFINE_SLOTS * 2)
            .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))
    }

    /// 从正 x 方向开始按半平面、共点切向和曲率比较两个实际单侧分支。
    /// 前件是点已证明关联两个载体；比较与仿射位许可均须覆盖 8L+7，L 为实值分量位数。
    /// 直线方向按字典序，圆方向按 CCW 为正。O(L³) 时间及 O(L) 位独占工作。
    pub fn germs(&mut self, point: PointInput<'_, '_, '_>,
        (left, ld): (CanonicalCarrier<'_, '_, '_>, SourceDirection),
        (right, rd): (CanonicalCarrier<'_, '_, '_>, SourceDirection),
        affine: &mut [u32],
    ) -> Result<Ordering> {
        let words = Self::germ_workspace_words(self.0.capacity.input_max_bits())?;
        let affine = affine.get_mut(..words).ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
        let left = Germ { carrier: left, reversed: ld == SourceDirection::Reverse };
        let right = Germ { carrier: right, reversed: rd == SourceDirection::Reverse };
        germ::compare(left, right, point, affine, words / (AFFINE_SLOTS * 2), &mut self.0)
    }

    /// 取从正 x 开始的角度序的一位半平面键，前件是指定点关联实际载体。
    pub fn germ_in_lower_half(&mut self, point: PointInput<'_, '_, '_>, carrier: CanonicalCarrier<'_, '_, '_>, direction: SourceDirection) -> Result<bool> {
        Germ { carrier, reversed: direction == SourceDirection::Reverse }.lower_half(point, &mut self.0)
    }

    /// 已验证圆上点在中心水平线时返回其左右方向。O(L³)，工作 O(L) 位。
    pub fn horizontal_extreme(&mut self, point: PointInput<'_, '_, '_>, circle: RationalCircleInput<'_, '_, '_>) -> Result<Option<Ordering>> {
        horizontal_extreme(point, circle, &mut self.0)
    }

    /// 对已验证圆上的原事件点或构造点识别左右极值，沿用精确比较许可。
    /// O(L³) 时间和 O(L) 位独占工作区，数值或取消错误原样返回。
    pub fn refined_horizontal_extreme(
        &mut self,
        point: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        circle: RationalCircleInput<'_, '_, '_>,
    ) -> Result<Option<Ordering>> {
        if self.scalars(point.radical(1)?, (&QuadraticRef::rational(circle.k)).into())? != Ordering::Equal {
            return Ok(None);
        }
        Ok(Some(self.scalars(point.radical(0)?, (&QuadraticRef::rational(circle.h)).into())?))
    }
}

fn horizontal_extreme(
    point: PointInput<'_, '_, '_>,
    circle: RationalCircleInput<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Option<Ordering>> {
    let Comparison { workspace, capacity, cancel } = cmp;
    if scalar(point.y, &QuadraticRef::rational(circle.k), workspace, capacity, *cancel)? != Ordering::Equal {
        return Ok(None);
    }
    Ok(Some(scalar(point.x, &QuadraticRef::rational(circle.h), workspace, capacity, *cancel)?))
}
