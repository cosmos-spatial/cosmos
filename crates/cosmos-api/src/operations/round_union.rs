use crate::{AlgebraicRegion, CancellationToken, Result, RoundSupport};
use core::mem::size_of;

/// 一次构造所有异宽圆端材料的精确并集。结果自持，可继续定位、读取边界和做二维正则布尔。
pub fn union_round_supports(input: &[RoundSupport]) -> Result<AlgebraicRegion> {
    union_round_supports_with_cancel(input, CancellationToken::empty())
}

/// 将同一坐标系的点、闭直段、有向弧与整圆周各自按直径加宽后取并。
///
/// 每项直径以整纳米给出，奇数直径保留半纳米半径。至多 u32::MAX 项。
/// 零直径不贡献面积，仍按原号检查支撑。空批和全零批次返回空区域。
/// 整圆按圆周加宽，内孔仅在加宽半径达到原半径时消失。
/// 输入只在调用期借用。非法支撑、资源失败或取消时不返回部分区域。
/// N 项产生 O(N) 个局部块，其余成本由一次共同排列的候选、真实事件、
/// 分量探测与精确数值位长决定。密集输入可产生二次规模的交点。
pub fn union_round_supports_with_cancel(
    input: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<AlgebraicRegion> {
    let control = size_of::<([&[RoundSupport]; 4], [CancellationToken<'_>; 4],
        [Result<AlgebraicRegion>; 4], [u64; 4])>() as u64;
    cosmos_region_boundary_checker::publish_round_union(input, cancel, control).map(AlgebraicRegion)
}

use crate::{AlgebraicOrdinaryIntersection, RegionBooleanOperation};
use cosmos_region_boundary_checker::{PublishedAlgebraicRegion, PublishedErosion};

/// @brief 分别以两批闭圆端材料的并集为左右操作数，执行一次二维正则布尔。
/// @param operation 差为左减右。两侧各自的重叠和重复只覆盖一次。
/// @pre 每批至多 u32::MAX 项，处于同一 P0 坐标系。原号按左后右拼接。
/// @return 空批与零直径不贡献材料，零直径仍校验支撑。非法输入、精确容量不足、
/// 超出工作集、核验失败或取消时不交付部分区域。
/// @complexity 两批一起建立一次解析排列。局部块数与输入数成正比，后续按闭盒
/// 候选、真实事件、分量探测和数值位长计费。密集输入可能产生二次规模的事件。
/// @thread_safety 只读借用限本次调用，可共享切片。成功结果自持。
pub fn boolean_round_supports(
    left: &[RoundSupport], right: &[RoundSupport], operation: RegionBooleanOperation,
) -> Result<AlgebraicRegion> {
    boolean_round_supports_with_cancel(left, right, operation, CancellationToken::empty())
}

/// 可取消的两批异宽材料布尔。结果不保留对输入的引用。
pub fn boolean_round_supports_with_cancel(
    left: &[RoundSupport], right: &[RoundSupport], operation: RegionBooleanOperation, cancel: CancellationToken<'_>,
) -> Result<AlgebraicRegion> {
    boolean_with_outer([left, right], operation, cancel, 0)
}

pub(crate) fn boolean_with_outer(
    input: [&[RoundSupport]; 2], operation: RegionBooleanOperation, cancel: CancellationToken<'_>, outer: u64,
) -> Result<AlgebraicRegion> {
    let control = size_of::<(
        [[&[RoundSupport]; 2]; 4], [CancellationToken<'_>; 4], [RegionBooleanOperation; 4],
        [Result<AlgebraicRegion>; 4], [Result<PublishedAlgebraicRegion>; 3], [u64; 4],
    )>();
    cosmos_region_boundary_checker::boolean_round_batches(input, operation, cancel, crate::bridge::with_control(outer, control)?)
        .map(AlgebraicRegion)
}

/// 两批材料并集的普通闭集合交。输入、失败和排列成本同 [boolean_round_supports]。
/// 另按实际顶点、原子、经过及输出位长处理余线和孤点。接触曲段可在局部块端点细分。
pub fn intersect_round_supports_ordinary(
    left: &[RoundSupport], right: &[RoundSupport],
) -> Result<AlgebraicOrdinaryIntersection> {
    intersect_round_supports_ordinary_with_cancel(left, right, CancellationToken::empty())
}

/// 可取消的两批普通交。一次交付面积、余线、孤点，可以分别持有和释放。
pub fn intersect_round_supports_ordinary_with_cancel(
    left: &[RoundSupport], right: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<AlgebraicOrdinaryIntersection> {
    ordinary_with_outer([left, right], cancel, 0)
}

pub(crate) fn ordinary_with_outer(
    input: [&[RoundSupport]; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<AlgebraicOrdinaryIntersection> {
    let control = size_of::<(
        [[&[RoundSupport]; 2]; 4], [CancellationToken<'_>; 4],
        [Result<AlgebraicOrdinaryIntersection>; 4], [Result<PublishedErosion>; 3], [u64; 4],
    )>();
    cosmos_region_boundary_checker::intersect_round_batches_ordinary(input, cancel, crate::bridge::with_control(outer, control)?)
        .map(AlgebraicOrdinaryIntersection::from_published)
}
