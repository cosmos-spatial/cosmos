use crate::{PrimitiveFragment, overlap_preflight::invalid};
use cosmos_foundation::Result;
use cosmos_numeric::{QuadraticBranch, QuadraticRef, RadicalRef};

/// 同一原片上的端点或真实上下极点。极点不物化为有理数或近似值。
#[derive(Clone, Copy)]
pub enum HorizontalPoint {
    Start,
    End,
    Pole(QuadraticBranch),
}

impl HorizontalPoint {
    /// 读取同一原片上该点的指定精确坐标。轴号 0 为 x，1 为 y。
    pub fn coordinate<'a, 'n, 'd>(self, fragment: PrimitiveFragment<'a, 'n, 'd>, axis: usize)
        -> Result<RadicalRef<'a, 'n, 'd>>
    {
        match (self, fragment) {
            (Self::Pole(branch), PrimitiveFragment::Arc { circle, .. }) => match axis {
                0 => Ok((&QuadraticRef::rational(circle.h)).into()),
                1 => RadicalRef::new(circle.k, branch, circle.radius_squared),
                _ => Err(invalid()),
            },
            (Self::Pole(_), _) => Err(invalid()),
            (source, PrimitiveFragment::Arc { endpoints, .. } | PrimitiveFragment::Segment { endpoints, .. }) => {
                let point = endpoints[usize::from(matches!(source, Self::End))];
                [point.x, point.y].get(axis).copied().map(Into::into).ok_or_else(invalid)
            }
        }
    }
}

/// 非水平支按严格低、高 y 组织。圆根支明确给出中心左侧或右侧。
/// 水平直段单列为闭边界，不参与半开穿越计数。
#[derive(Clone, Copy)]
pub enum MonotoneBranch {
    Horizontal,
    Crossing {
        low: HorizontalPoint,
        high: HorizontalPoint,
        circle_side: Option<QuadraticBranch>,
    },
}
