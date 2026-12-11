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

/// Safety：有效独占上下文及可写最高维。操作数均为普通区域或均为普通线集。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_intersection_dimension(
    ctx: *mut Opaque, a: Handle, b: Handle, out: *mut i32,
) -> Status {
    // Safety：先核验输出、实际类型和归属，再调用不物化交集的原生入口。
    unsafe {
        work(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let (a, b) = (context.get(a)?, context.get(b)?);
            let outer = context.outer(a.borrowed(Some(b))?, QUERY_CONTROL + 4)?;
            let dimension = match (a, b) {
                (Object::Region(a), Object::Region(b)) => match bridge::region_dimension(a, b, outer, context.cancel()).map_err(kernel)? {
                    RegionIntersectionDimension::Empty => -1,
                    RegionIntersectionDimension::Point => 0,
                    RegionIntersectionDimension::Curve => 1,
                    RegionIntersectionDimension::Area => 2,
                },
                (Object::Wire(a), Object::Wire(b)) => match bridge::wire_dimension(a, b, outer, context.cancel()).map_err(kernel)? {
                    WireIntersectionDimension::Empty => -1,
                    WireIntersectionDimension::PointsOnly => 0,
                    WireIntersectionDimension::Curve => 1,
                },
                _ => return Err(HANDLE),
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
