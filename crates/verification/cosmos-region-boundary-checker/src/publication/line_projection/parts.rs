//! 将同一普通交的外部邻边、共同闭边与独立点依次编号。按需读取，载荷不复制。
use super::{
    LineProjectionCost, LineProjectionFrame, ProjectionPart, PublishedLineProjection, curve_source::Curves, entry, point_source::Points,
    scalar::{Scalar, Value}, source::{Source, span},
};
use crate::{
    PublishedContactCurves, PublishedIsolatedContacts, PublishedRegion, PublishedRegionComponent,
    error::{capacity_error, observe_at, rejected, require},
};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::{FragmentInputLimbs, PointInput};
use cosmos_numeric::QuadraticRef;
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_support_checker::{PublishedSupport, PublishedSupportContacts};
use core::mem::size_of;

type Projection = (PublishedLineProjection, LineProjectionCost);

pub(super) struct Parts<'a> {
    area: Option<(&'a PublishedRegion, PublishedRegionComponent<'a>)>,
    curves: Curves<'a>,
    pub(super) points: Points<'a>,
    pub(super) edges: usize,
    pub(super) total: usize,
}

impl<'a> Parts<'a> {
    pub(super) fn new(
        area: Option<&'a PublishedRegion>, curves: Curves<'a>, points: Points<'a>,
    ) -> Result<Self> {
        let area = area.map(|r| r.component(0).map(|c| (r, c)).ok_or_else(rejected)).transpose()?;
        let exterior = area.as_ref().map_or(0, |(_, c)| c.member_count());
        let edges = exterior.checked_add(curves.count()).ok_or_else(capacity_error)?;
        let total = edges.checked_add(points.count()?).ok_or_else(capacity_error)?;
        Ok(Self { area, curves, points, edges, total })
    }

    /// 从原件重新读取目录和数量，检查编号切分。两段减法同时排除计数下溢。
    pub(super) fn verify_binding(&self) -> Result<()> {
        require(self.total.checked_sub(self.edges) == Some(self.points.count()?))?;
        let tail = self.curves.count();
        let first = self.edges.checked_sub(tail).ok_or_else(rejected)?;
        if let Some((region, exterior)) = &self.area {
            Source::Region(region, exterior).verify_binding()?;
            require(first == region.component(0).ok_or_else(rejected)?.member_count())
        } else {
            require(first == 0)
        }
    }

    pub(super) fn edge(
        &'a self, mut index: usize, checked: bool, cancel: CancellationToken<'_>,
    ) -> Result<FragmentInputLimbs<'a>> {
        if let Some((r, exterior)) = &self.area {
            if index < exterior.member_count() {
                return Source::Region(r, exterior).edge(index, checked, cancel);
            }
            index -= exterior.member_count();
        }
        self.curves.edge(index, cancel)
    }

    pub(super) fn borrow(&self) -> Result<(u64, [[usize; 2]; 3])> {
        let (mut bytes, points) = self.points.borrow()?;
        let mut ranges = [[0; 2], [0; 2], points];
        if let Some((region, _)) = &self.area {
            bytes = bytes.checked_add(region.borrowed_bytes()?).ok_or_else(capacity_error)?;
            ranges[0] = span(region.payload().words)?;
        }
        let (cost, words) = self.curves.borrow()?;
        bytes = bytes.checked_add(cost).ok_or_else(capacity_error)?;
        ranges[1] = words;
        Ok((bytes, ranges))
    }
}

pub(super) fn control(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [Parts<'_>; 3], [Curves<'_>; 6], [Points<'_>; 8], [PublishedRegionComponent<'_>; 4],
        [LineProjectionFrame<'_>; 5], [Result<Projection>; 5], [CancellationToken<'_>; 8],
        [Scalar<'_>; 8], [Value<'_>; 12], [QuadraticRef<'_, '_, '_>; 6], [PointInput<'_, '_, '_>; 4],
        [ProjectionPart<'_>; 3], [Point; 4], [u32; 8], [[usize; 2]; 14], [usize; 36],
    )>() as u64;
    outer.checked_add(local).ok_or_else(capacity_error)
}

pub(super) fn project(
    area: Option<&PublishedRegion>, curves: Curves<'_>, points: Points<'_>,
    frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Projection> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let parts = Parts::new(area, curves, points)?;
    entry::project(Source::Parts(&parts), frame, cancel, control(outer)?)
}

/// 合并已发布三部分的直线投影。SDK 传入同一普通交的原始持有者。
pub fn project_ordinary_parts(
    area: &PublishedRegion, curves: &PublishedContactCurves, points: &PublishedIsolatedContacts,
    frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Projection> {
    project(Some(area), Curves::Contacts(curves), Points::Contacts(points), frame, cancel, outer)
}

/// 同时投影线线或线面普通交的全边和全部孤点。两个持有者均由同一份 SDK 结果借入。
pub fn project_wire_parts(
    curves: &PublishedSupport, points: &PublishedSupportContacts, frame: LineProjectionFrame<'_>,
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<Projection> {
    project(None, Curves::Wire(curves), Points::Wire(points), frame, cancel, outer)
}

impl LineProjectionFrame<'_> {
    /// @brief 将单个 P0 点沿本帧投影为自持的精确单点区间，参数为 (P−O)·d / (d·d)。
    /// @post d 非零且四个有理分量规范时按真实点值求解。无效帧或执行失败无部分结果。
    /// @complexity 固定次数精确算术，时间及受控暂存随参数的实际幅值增长。
    pub fn project_point(self, point: Point) -> Result<PublishedLineProjection> {
        self.project_point_with_cancel(point, CancellationToken::empty())
    }

    /// 点按值传入，调用期间只读借用帧，可取消。
    pub fn project_point_with_cancel(
        self, point: Point, cancel: CancellationToken<'_>,
    ) -> Result<PublishedLineProjection> {
        self.project_point_with_cost(point, cancel).map(|(value, _)| value)
    }

    /// 同时返回受控成本，点值无外部存储借用，参与边数为零。
    pub fn project_point_with_cost(
        self, point: Point, cancel: CancellationToken<'_>,
    ) -> Result<Projection> {
        ProjectionPart::Point(point).project(self, cancel, 0)
    }

    /// @brief 只投影线线或线面普通交的独立点，参数相等时保留一个单点。
    /// @post 结果自持，空输入也保留参数帧。失败不交付部分结果。
    /// @complexity P 个点需 O(P log(P+1)) 次比较，另计精确幅值。
    pub fn project_wire_points(self, points: &PublishedSupportContacts) -> Result<PublishedLineProjection> {
        self.project_wire_points_with_cancel(points, CancellationToken::empty())
    }

    /// 只读借用该组孤点和参数帧，可取消。
    pub fn project_wire_points_with_cancel(
        self, points: &PublishedSupportContacts, cancel: CancellationToken<'_>,
    ) -> Result<PublishedLineProjection> {
        self.project_wire_points_with_cost(points, cancel).map(|(value, _)| value)
    }

    /// 同时返回实际受控成本，参与边数为零。
    pub fn project_wire_points_with_cost(
        self, points: &PublishedSupportContacts, cancel: CancellationToken<'_>,
    ) -> Result<Projection> {
        ProjectionPart::WireIsolatedPoints(points).project(self, cancel, 0)
    }

    /// @brief 直接将规范整纳米点集投影到本参数帧，等值点仅保留一次。
    /// @post 按 t 递增给出自持单点闭区间。错误无部分结果，空集同样检查参数帧。
    /// @complexity P 个点需 O(P log(P+1)) 次比较，另计有理幅值。
    pub fn project_points(self, points: &PointSet) -> Result<PublishedLineProjection> {
        self.project_points_with_cancel(points, CancellationToken::empty())
    }

    /// 调用期间只读借用点集和帧，可取消。
    pub fn project_points_with_cancel(
        self, points: &PointSet, cancel: CancellationToken<'_>,
    ) -> Result<PublishedLineProjection> {
        self.project_points_with_cost(points, cancel).map(|(projection, _)| projection)
    }

    /// 返回本次成本，点集的参与边数恒为零。
    pub fn project_points_with_cost(self, points: &PointSet, cancel: CancellationToken<'_>) -> Result<Projection> {
        ProjectionPart::PointSet(points).project(self, cancel, 0)
    }
}

impl PublishedContactCurves {
    /// @brief 将全部解析闭接触曲段投影到给定有理直线，合并相接区间，保留独立的点像。
    /// @post 结果自持，空输入仍保留参数帧。错误无部分结果。
    /// @complexity E 条曲段需 O(E log(E+1)) 次比较，另计精确幅值。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<PublishedLineProjection> {
        self.project_onto_line_with_cancel(frame, CancellationToken::empty())
    }

    /// 只读借用所有曲段与帧，可取消。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<PublishedLineProjection> {
        self.project_onto_line_with_cost(frame, cancel).map(|(projection, _)| projection)
    }

    /// 同时返回实际参与的闭边数和受控存储成本。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Projection> {
        ProjectionPart::ContactCurves(self).project(frame, cancel, 0)
    }
}

impl PublishedIsolatedContacts {
    /// @brief 取普通交全部孤点的精确线性像。同一投影参数只出现一次。
    /// @post 结果自持，空输入仍保留参数帧。错误无部分结果。
    /// @complexity P 个孤点需 O(P log(P+1)) 次比较，另计精确幅值。
    pub fn project_onto_line(&self, frame: LineProjectionFrame<'_>) -> Result<PublishedLineProjection> {
        self.project_onto_line_with_cancel(frame, CancellationToken::empty())
    }

    /// 只读借用全部孤点与帧，可取消。
    pub fn project_onto_line_with_cancel(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<PublishedLineProjection> {
        self.project_onto_line_with_cost(frame, cancel).map(|(projection, _)| projection)
    }

    /// 返回本次成本，孤点的参与边数恒为零。
    pub fn project_onto_line_with_cost(
        &self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Projection> {
        ProjectionPart::IsolatedPoints(self).project(frame, cancel, 0)
    }
}
