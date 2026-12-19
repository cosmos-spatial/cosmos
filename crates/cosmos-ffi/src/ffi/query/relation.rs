use super::{QUERY_CONTROL, check_spans};
use crate::{
    abi::{ExactContour, Fragment, Handle, MAX_FRAGMENTS},
    ffi::{Opaque, work, span, with_input},
    object::Object,
    status::{ARGUMENT, HANDLE, LIMIT, Status, kernel},
};
use cosmos_api::{
    ContourPassage, ContourPassageKind, ContourRelationKind, ContourRelationReport,
    OriginalFragmentPosition, RegionIntersectionDimension, WireIntersectionDimension, bridge,
};

use cosmos_api::{RegionPointLocation, RegionRelation};
use std::mem::size_of;

#[cfg(test)]
mod tests;

#[repr(C)]
pub(crate) struct RegionMatrix {
    cells: [[i32; 3]; 3],
    intersection_dimension: i32,
    intersects: u32,
    touches: u32,
    covers: u32,
    covered_by: u32,
    contains_in_interior: u32,
    same_set: u32,
    overlaps: u32,
}

const REGION_CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [RegionMatrix; 3], [RegionRelation; 4], [cosmos_api::RegionRef<'static>; 4],
    [RegionPointLocation; 9], [RegionIntersectionDimension; 9], [usize; 16],
)>() as u64;

fn dimension_code(value: RegionIntersectionDimension) -> i32 {
    match value {
        RegionIntersectionDimension::Empty => -1,
        RegionIntersectionDimension::Point => 0,
        RegionIntersectionDimension::Curve => 1,
        RegionIntersectionDimension::Area => 2,
    }
}

/// 所有字段来自同一份已核关系。明确排列内、边、外，不依赖原生枚举的物理布局。
pub(super) fn matrix(r: RegionRelation) -> RegionMatrix {
    use RegionPointLocation::{Boundary, Exterior, Interior};
    let order = [Interior, Boundary, Exterior];
    RegionMatrix {
        cells: order.map(|left| order.map(|right| dimension_code(r.dimension(left, right)))),
        intersection_dimension: dimension_code(r.intersection_dimension()),
        intersects: u32::from(r.intersects()),
        touches: u32::from(r.touches()),
        covers: u32::from(r.covers()),
        covered_by: u32::from(r.covered_by()),
        contains_in_interior: u32::from(r.contains_in_interior()),
        same_set: u32::from(r.same_set()),
        overlaps: u32::from(r.overlaps()),
    }
}

/// 两个句柄可为同一槽，也可共享外扩原料。C 仅移交一次区域借用并集。
/// 下层按物理持有关系重计，取消状态由桥接单独移交。
fn regions(
    context: &crate::context::Context, a: &Object, b: &Object, output: u64,
) -> crate::status::Result<RegionRelation> {
    let (left, right) = (a.region_ref()?, b.region_ref()?);
    let outer = context.outer(a.borrowed(Some(b))?, REGION_CONTROL.checked_add(output).ok_or(LIMIT)?)?;
    bridge::relate_regions(left, right, outer, context.cancel()).map_err(kernel)
}

/// @brief 精确读取两份普通或代数区域的内、边、外九格关系及含界谓词。
/// @post 左行为首输入，右列为次输入。两空同集，只有外外格有面积。取消、预算和
/// 核验失败不写回。结果内联，不占对象槽，不保留输入句柄或借用。
/// @complexity 共同排列后额外时间按真实顶点、原子、经过计，空间按顶点和原子计。
/// # Safety
/// 创建线程独占本 DLL 存活上下文。out 对齐，独占可写一个完整记录，与上下文
/// 及其存储分离。调用方保持全部前件至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_relate_regions(
    ctx: *mut Opaque, a: Handle, b: Handle, out: *mut RegionMatrix,
) -> Status {
    // Safety：先核对互斥输出与两个句柄，完整转换并最终观察取消后才一次写回。
    unsafe { work(ctx, |context| {
        check_spans(ctx, &[span(out, 1)?])?;
        let result = regions(context, context.get(a)?, context.get(b)?, size_of::<RegionMatrix>() as u64)?;
        let row = matrix(result);
        context.check_cancel()?;
        out.write(row);
        Ok(())
    }) }
}

/// 普通区域对和线集对保留原有维度路径，涉及代数区域时读取同次九格中的闭交维度。
/// 两区域共边或点接触可产生低维交。取消及失败保持输出，复杂度沿用各原生入口。
/// # Safety
/// 本 DLL 的活上下文由创建线程独占。out 对齐、独占可写一个 i32，
/// 与上下文及其存储分离，直至同步返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_intersection_dimension(
    ctx: *mut Opaque, a: Handle, b: Handle, out: *mut i32,
) -> Status {
    // Safety：先核验输出、实际类型和归属，再调用不物化交集的原生入口。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let (a, b) = (context.get(a)?, context.get(b)?);
            let dimension = match (a, b) {
                (Object::Region(left), Object::Region(right)) => {
                    let outer = context.outer(a.borrowed(Some(b))?, QUERY_CONTROL + 4)?;
                    dimension_code(bridge::region_dimension(left, right, outer, context.cancel()).map_err(kernel)?)
                }
                (Object::Wire(left), Object::Wire(right)) => {
                    let outer = context.outer(a.borrowed(Some(b))?, QUERY_CONTROL + 4)?;
                    match bridge::wire_dimension(left, right, outer, context.cancel()).map_err(kernel)? {
                        WireIntersectionDimension::Empty => -1,
                        WireIntersectionDimension::PointsOnly => 0,
                        WireIntersectionDimension::Curve => 1,
                    }
                }
                _ => dimension_code(regions(context, a, b, size_of::<i32>() as u64)?.intersection_dimension()),
            };
            context.check_cancel()?;
            out.write(dimension);
            Ok(())
        })
    }
}

/// Safety：有效独占上下文及对齐可写句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_boundary(ctx: *mut Opaque, owner: Handle, out: *mut Handle) -> Status {
    // Safety：完成类型核验和发布后再写句柄。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let object = context.get(owner)?;
            let Object::Region(region) = object else { return Err(HANDLE); };
            context.has_room()?;
            let control = QUERY_CONTROL + 8;
            let outer = context.outer(object.borrowed(None)?, control)?;
            let wire = bridge::boundary(region, outer, context.cancel()).map_err(kernel)?;
            out.write(context.publish_work(Object::Wire(wire), control)?);
            Ok(())
        })
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Source {
    contour: u64,
    fragment: u64,
}

impl From<OriginalFragmentPosition> for Source {
    fn from(value: OriginalFragmentPosition) -> Self {
        Self { contour: value.contour(), fragment: value.fragment() }
    }
}

const ABSENT: Source = Source { contour: u64::MAX, fragment: u64::MAX };

#[repr(C)]
pub(crate) struct Passage {
    kind: u32,
    reserved: u32,
    fragments: [Source; 2],
}

fn passage(value: ContourPassage) -> Passage {
    let kind = match value.kind() {
        ContourPassageKind::Interior => 1,
        ContourPassageKind::Join => 2,
        ContourPassageKind::OpenStart => 3,
        ContourPassageKind::OpenEnd => 4,
    };
    let fragments = match value.join() {
        Some(pair) => pair.map(Source::from),
        None => [value.fragment().expect("单段经过具有片段位置").into(), ABSENT],
    };
    Passage { kind, reserved: 0, fragments }
}

#[repr(C)]
pub(crate) struct Relation {
    kind: u32,
    reserved: u32,
    passages: [Passage; 2],
}

fn relation(value: Option<ContourRelationReport>) -> Relation {
    let Some(value) = value else {
        return Relation { kind: 0, reserved: 0,
            passages: std::array::from_fn(|_| Passage { kind: 0, reserved: 0, fragments: [ABSENT; 2] }) };
    };
    let kind = match value.kind() {
        ContourRelationKind::Crossing => 1,
        ContourRelationKind::Contact => 2,
        ContourRelationKind::Overlap => 3,
    };
    let passages = match value.passages() {
        Some(pair) => pair.map(passage),
        None => value.overlap().expect("重叠具有两个原片段").map(|fragment| Passage {
            kind: 5, reserved: 0, fragments: [fragment.into(), ABSENT],
        }),
    };
    Relation { kind, reserved: 0, passages }
}

/// Safety：有效独占上下文、完整只读原片段及目录、独占可写关系记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_contour_relation(
    ctx: *mut Opaque, fragments: *const Fragment, fragment_count: u32,
    contours: *const ExactContour, contour_count: u32, scope: u32, out: *mut Relation,
) -> Status {
    // Safety：原轮廓在本次校验后借用，结果只含可脱离输入的编号。
    unsafe {
        work(ctx, |context| {
            let (fragment_count, contour_count) = (fragment_count as usize, contour_count as usize);
            if fragment_count > MAX_FRAGMENTS || contour_count > MAX_FRAGMENTS { return Err(LIMIT); }
            let cross = match scope { 0 => false, 1 => true, _ => return Err(ARGUMENT) };
            check_spans(ctx, &[span(fragments, fragment_count)?, span(contours, contour_count)?, span(out, 1)?])?;
            let result = with_input(fragments, fragment_count, |fragments| {
                with_input(contours, contour_count, |contours| {
                    crate::region::with_directed_contours(
                        context, fragments, contours, QUERY_CONTROL + std::mem::size_of::<Relation>() as u64,
                        |ranges, outer| bridge::contour_relation(ranges, cross, outer, context.cancel()).map_err(kernel),
                    )
                })
            })?;
            let result = relation(result);
            context.check_cancel()?;
            out.write(result);
            Ok(())
        })
    }
}
