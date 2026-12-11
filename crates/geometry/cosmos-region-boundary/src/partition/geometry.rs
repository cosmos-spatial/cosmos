use cosmos_intersection::{
    ArcDirection, ArrangementComponents, CanonicalCarrier, RationalCircleInput, RationalLineInput,
    SourceDirection,
};

/// 配合规范边的有序端点读取真实闭片段；圆弧方向区分互补的区间。
#[derive(Clone, Copy)]
pub enum RegionBoundaryGeometry<'a, 'n, 'd> {
    Segment(RationalLineInput<'a, 'n, 'd>),
    Arc {
        circle: RationalCircleInput<'a, 'n, 'd>,
        direction: ArcDirection,
    },
}

impl<'a, 'n, 'd> RegionBoundaryGeometry<'a, 'n, 'd> {
    pub(super) fn from_half(
        skeleton: &ArrangementComponents<'_, 'a, 'n, 'd>,
        half: usize,
    ) -> Option<Self> {
        let half = skeleton.half_edge(half)?;
        let source = carrier_source(skeleton, half.atom)?;
        Some(match carrier(skeleton, source)? {
            CanonicalCarrier::Line(line) => Self::Segment(line),
            CanonicalCarrier::Circle(circle) => {
                let direction = match half.direction {
                    SourceDirection::Forward => ArcDirection::Counterclockwise,
                    SourceDirection::Reverse => ArcDirection::Clockwise,
                };
                Self::Arc { circle, direction }
            }
        })
    }
}

pub(super) fn carrier_source(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    atom: usize,
) -> Option<usize> {
    Some(skeleton.rotation().events().edge(atom)?.carrier_source())
}

pub(super) fn carrier<'a, 'n, 'd>(
    skeleton: &ArrangementComponents<'_, 'a, 'n, 'd>,
    source: usize,
) -> Option<CanonicalCarrier<'a, 'n, 'd>> {
    // 代表源的片段可能不覆盖该子边，只读取真实载体。
    Some(skeleton.rotation().events().source_fragment(source)?.into())
}
