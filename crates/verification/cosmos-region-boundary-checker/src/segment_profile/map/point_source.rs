use super::super::ClearanceParameter;
use crate::arc_profile::ArcClearanceParameter;
use crate::arc_profile::expected_chart;
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::foot_coordinate::Source;
use cosmos_region_boundary::arc_profile::CircularSource;

/// 两种真实行程公式。保留已签发的位置坐标与原始路径，不能用任意参数拼接。
#[derive(Clone, Copy)]
pub(super) enum PointSource {
    Line([Point; 2], ClearanceParameter),
    Circular(CircularSource, ArcClearanceParameter),
}

impl PointSource {
    /// 按已核对的真参数和原始路径给出同一代数源。圆图直接按象限恢复。
    pub(super) fn algebraic(self) -> Result<Source> {
        Ok(match self {
            Self::Line(path, t) => Source::Line(path, t.0),
            Self::Circular(path, t) => {
                let (center, chart) = expected_chart(path, t.chart)?;
                Source::Circular { center, u: chart.u, w: chart.w, root: t.root }
            }
        })
    }
}
