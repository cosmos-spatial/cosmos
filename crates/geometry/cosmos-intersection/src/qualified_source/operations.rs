use core::cmp::Ordering;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::QuadraticComparisonCapacity;

use crate::{
    ArcDirection, FragmentPointLocation, PointInput, PrimitiveFragment,
    endpoint_check::{common_domain, point_on_carrier},
    fragment_interval::{ArcInterval, LineInterval},
    overlap_preflight::{bits, check_endpoint_bits, invalid, observe},
    pair_query::check_qualified_bits,
    segment_order::lexical,
};

use super::QualifiedFragment;
use PrimitiveFragment::{Arc, Segment};

impl<'a, 'n, 'd> QualifiedFragment<'a, 'n, 'd> {
    /// 检查单个闭线段或有向圆弧并签发仅借原片的资格。要求载体合法、两端不同，
    /// 各端点的坐标共享二次域并确在载体上。同端点弧不表示整圆。
    /// 许可 L 覆盖全部规范有理分量，独占初始化工作区按 `amplitude_layout` 提供。
    /// 先观察取消，再核完整存储。非法几何及不足许可按单片检查的错误合同返回。
    /// 时间 O(L³)，辅助位数 O(L)，无动态分配。返回值可在工作区释放后使用。
    pub fn validate(
        fragment: PrimitiveFragment<'a, 'n, 'd>,
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        check_workspace(workspace, capacity)?;
        let limit = capacity.input_max_bits();
        let result = Self::check(fragment, [limit; 2], workspace, capacity, cancel)?;
        observe(cancel)?;
        Ok(result)
    }

    /// 精确定位点在原有向片段的起端、末端、相对内部或片外。
    /// `point` 与原片使用相同坐标系和单位，其 x、y 须共享一个二次域。
    /// 原片各端点与查询点可用不同二次域。查询点无共享域时返回 `ContractMismatch`；
    /// 合法点不满足载体方程或超出有向区间时返回 `Outside`。
    /// 许可 L 覆盖载体、两端及查询点的分量。先取消，再核容量及独占初始化工作区。
    /// 时间 O(L³)，辅助位数 O(L)，无动态分配；底层数值与取消错误原传。
    pub fn locate_point(
        self,
        point: PointInput<'_, '_, '_>,
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<FragmentPointLocation> {
        observe(cancel)?;
        check_workspace(workspace, capacity)?;
        let limit = capacity.input_max_bits();
        check_qualified_bits(self, [limit; 2])?;
        check_endpoint_bits([point], limit)?;
        if !common_domain(point, workspace, capacity, cancel)? {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let location = if point_on_carrier(point, self.fragment.into(), workspace, capacity, cancel)? {
            location_on_carrier(self.fragment, point, workspace, capacity, cancel)?
        } else {
            FragmentPointLocation::Outside
        };
        observe(cancel)?;
        Ok(location)
    }

    /// 反转遍历并保持同一闭支撑。弧同时反转起止端及弧向，保持原长弧或短弧。
    /// O(1) 时间及空间，结果继续只借原片，不需要工作区或分配。
    pub fn reversed(self) -> Self {
        let fragment = match self.fragment {
            Segment { line, endpoints: [a, b] } => Segment { line, endpoints: [b, a] },
            Arc { circle, endpoints: [a, b], direction } => {
                let direction = match direction {
                    ArcDirection::Clockwise => ArcDirection::Counterclockwise,
                    ArcDirection::Counterclockwise => ArcDirection::Clockwise,
                };
                Arc { circle, endpoints: [b, a], direction }
            }
        };
        Self { fragment, limits: self.limits }
    }

    /// 在已给严格内点处按原遍历次序分成两份已检非零闭片段。
    /// 内点是首片末端和次片起端。两片保持原载体及弧向，支撑并集等于原片。
    /// 端点、片外点和不同域的坐标对均以 `ContractMismatch` 拒绝，不返回半份结果。
    /// 容量、工作区、取消与复杂度同 `locate_point`。结果只借原片和给定点。
    pub fn split_at(
        self,
        point: PointInput<'a, 'n, 'd>,
        workspace: &mut [u32],
        capacity: &QuadraticComparisonCapacity,
        cancel: CancellationToken<'_>,
    ) -> Result<[Self; 2]> {
        if self.locate_point(point, workspace, capacity, cancel)? != FragmentPointLocation::Interior {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let pieces = match self.fragment {
            Segment { line, endpoints: [a, b] } => [[a, point], [point, b]].map(|endpoints| Segment { line, endpoints }),
            Arc { circle, endpoints: [a, b], direction } => {
                [[a, point], [point, b]].map(|endpoints| Arc { circle, endpoints, direction })
            }
        };
        // 原端的许可继续适用，新增端点的中心及根内数都必须纳入。
        let [h, mut e] = self.limits;
        for scalar in [point.x, point.y] {
            e = e.max(bits(scalar.center()));
            if let Some(root) = scalar.radicand() {
                e = e.max(bits(root));
            }
        }
        observe(cancel)?;
        Ok(pieces.map(|fragment| Self { fragment, limits: [h, e] }))
    }
}

fn check_workspace(workspace: &[u32], capacity: &QuadraticComparisonCapacity) -> Result<()> {
    if workspace.len() < capacity.amplitude_layout().capacity() {
        return Err(invalid());
    }
    Ok(())
}

fn location_on_carrier(
    fragment: PrimitiveFragment<'_, '_, '_>,
    point: PointInput<'_, '_, '_>,
    workspace: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<FragmentPointLocation> {
    let [a, b] = match fragment {
        Arc { endpoints, .. } | Segment { endpoints, .. } => endpoints,
    };
    for (endpoint, location) in [(a, FragmentPointLocation::Start), (b, FragmentPointLocation::End)] {
        if lexical(endpoint, point, workspace, capacity, cancel)? == Ordering::Equal {
            return Ok(location);
        }
    }
    let inside = match fragment {
        Segment { .. } => LineInterval::new([a, b], workspace, capacity, cancel)?
            .contains(point, workspace, capacity, cancel)?,
        Arc { circle, direction, .. } => ArcInterval::new([a, b], circle, direction, workspace, capacity, cancel)?
            .contains(point, workspace, capacity, cancel)?,
    };
    Ok(if inside { FragmentPointLocation::Interior } else { FragmentPointLocation::Outside })
}
