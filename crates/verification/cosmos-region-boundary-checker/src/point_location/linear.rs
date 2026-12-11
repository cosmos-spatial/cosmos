use super::RegionPointLocation;
use crate::{PublishedRegion, error::observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{HorizontalPoint, HorizontalWorkspace, MonotoneBranch, split_horizontal};
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 从冻结的实际边界直接精确定位单点。
/// @pre 原片已发布，开边互不相交，任一边分隔材料与补集；查询坐标来自 P0。
/// @post 先识别闭边界；其余位置由从负无穷到查询点的穿越次数奇偶决定开内部。
/// @complexity E 条已发布边用 O(E) 次精确比较，算术暂存 O(G) 位，G 为有理分量的位宽许可。
pub(super) fn scan(region: &PublishedRegion, point: [i32; 2], ws: &mut HorizontalWorkspace<'_, '_>,
    cancel: CancellationToken<'_>) -> Result<RegionPointLocation>
{
    scan_edges(region, 0..region.edge_count(), point, Less, ws, cancel)
}

/// 精确半开穿越。edges 必须是完整闭边界，sweep 指定射线从左或从右出发。
/// 真边界优先于内部奇偶。对有界完整边界，两向射线得到相同位置。
pub(crate) fn scan_edges(
    region: &PublishedRegion, edges: impl Iterator<Item = usize>, point: [i32; 2],
    sweep: core::cmp::Ordering, ws: &mut HorizontalWorkspace<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<RegionPointLocation>
{
    use HorizontalPoint::{End, Start};
    let [x, y] = point;
    let mut inside = false;
    for edge in edges {
        observe(cancel)?;
        let read = ws.reborrow(&region.edge_input(edge, cancel)?)?;
        let view = ws.view(&read)?;
        let fragment = view.fragment();
        for branch in split_horizontal(fragment, &mut ws.predicates)?.into_iter().flatten() {
            match branch {
                MonotoneBranch::Horizontal => {
                    if ws.coordinate_cmp(Start.coordinate(fragment, 1)?, y)? != Equal { continue; }
                    let a = ws.coordinate_cmp(Start.coordinate(fragment, 0)?, x)?;
                    let b = ws.coordinate_cmp(End.coordinate(fragment, 0)?, x)?;
                    if a == Equal || b == Equal || a != b { return Ok(RegionPointLocation::Boundary); }
                }
                MonotoneBranch::Crossing { low, high, circle_side } => {
                    if ws.coordinate_cmp(low.coordinate(fragment, 1)?, y)? == Greater { continue; }
                    match ws.coordinate_cmp(high.coordinate(fragment, 1)?, y)? {
                        Less => (),
                        Equal => {
                            if ws.coordinate_cmp(high.coordinate(fragment, 0)?, x)? == Equal {
                                return Ok(RegionPointLocation::Boundary);
                            }
                        }
                        Greater => match ws.section_cmp_point((read.coefficients(), circle_side), point)? {
                            Equal => return Ok(RegionPointLocation::Boundary),
                            order if order == sweep => inside = !inside,
                            _ => (),
                        },
                    }
                }
            }
        }
    }
    Ok(if inside { RegionPointLocation::Interior } else { RegionPointLocation::Exterior })
}
