use super::{CONTROL, Opaque, TABLE_CONTROL, capacity_bytes, check_spans, input_outer, output, reserve, span, union_bytes, write_rows};
use crate::{abi::{Handle, Point}, ffi::{call, work, query::point, with_input}, object::Object,
    status::{HANDLE, INTERNAL, Status, kernel}};
use cosmos_api::{DiskContactKind, RegionIntersectionDimension, RoundSegmentClearanceKind, bridge};
use std::cmp::Ordering;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Disk {
    center: Point,
    diameter_nm: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct RoundSegment {
    center: [Point; 2],
    diameter_nm: u32,
}

#[repr(C)]
pub(crate) struct Hit {
    indices: [u64; 2],
    relation: i32,
    dimension: i32,
}

#[repr(C)]
pub(crate) struct Report {
    rows: u64,
    closed_box_pairs: u64,
    borrowed_bytes: u64,
    peak_controlled_bytes: u64,
    result_allocation_bytes: u64,
    kind: u32,
    reserved: u32,
}

macro_rules! disk_entry {
    ($name:ident, $run:ident, $variant:ident) => {
        /// Safety：独占上下文、有效只读输入及互斥可写句柄。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque, input: *const Disk, count: u32, out: *mut Handle,
        ) -> Status {
            // Safety：只在检查地址和全部圆心后借出已准入圆盘。
            unsafe { work(ctx, |context| {
                let count = count as usize;
                check_spans(ctx, &[span(input, count)?, span(out, 1)?])?;
                context.has_room()?;
                let result = with_input(input, count, |input| {
                    let live = TABLE_CONTROL + size_of_val(input) as u64;
                    let mut disks = reserve(context, count, live)?;
                    for &item in input {
                        context.check_cancel()?;
                        disks.push(cosmos_api::Disk { center: point(item.center)?, diameter_nm: item.diameter_nm });
                    }
                    bridge::$run(&disks, input_outer(context, live, &disks)?, context.cancel()).map(Object::$variant).map_err(kernel)
                })?;
                out.write(context.publish_work(result, CONTROL)?);
                Ok(())
            }) }
        }
    };
}

disk_entry!(cosmos_v1_disk_union, disk_union, Region);
disk_entry!(cosmos_v1_disk_contacts, disk_contacts, DiskContacts);

fn segment(input: RoundSegment) -> crate::status::Result<cosmos_api::RoundSegment> {
    let [a, b] = input.center;
    Ok(cosmos_api::RoundSegment { center: [point(a)?, point(b)?], diameter_nm: input.diameter_nm })
}

/// Safety：有效独占上下文与可写比较结果。输入两条记录按值传递。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_compare_round(
    ctx: *mut Opaque, left: RoundSegment, right: RoundSegment, threshold_nm: u32, out: *mut i32,
) -> Status {
    // Safety：验证两中心段后才写精确比较或空材料标记。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, TABLE_CONTROL)?;
        let a = segment(left)?;
        let b = segment(right)?;
        let order = cosmos_api::compare_round_segment_clearance(a.center, a.diameter_nm, b.center, b.diameter_nm, threshold_nm);
        context.check_cancel()?;
        out.write(match order {
            Some(Ordering::Less) => -1,
            Some(Ordering::Equal) => 0,
            Some(Ordering::Greater) => 1,
            None => 2,
        });
        Ok(())
    }) }
}

/// Safety：有效独占上下文，两段只读原输入及互斥可写句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_round_clearances(
    ctx: *mut Opaque, left: *const RoundSegment, left_count: u32,
    right: *const RoundSegment, right_count: u32, threshold_nm: u32, out: *mut Handle,
) -> Status {
    // Safety：两个角色分别转换，保持原序。原始源可互相重叠，但均须与输出互斥。
    unsafe { work(ctx, |context| {
        let a = left_count as usize;
        let b = right_count as usize;
        let a_span = span(left, a)?;
        let b_span = span(right, b)?;
        let out_span = span(out, 1)?;
        check_spans(ctx, &[a_span.clone(), out_span.clone()])?;
        check_spans(ctx, &[b_span.clone(), out_span])?;
        let live = TABLE_CONTROL + union_bytes([a_span, b_span]);
        context.has_room()?;
        let result = with_input(left, a, |left| with_input(right, b, |right| {
            let mut a = reserve(context, left.len(), live)?;
            for &item in left { context.check_cancel()?; a.push(segment(item)?); }
            let mut b = reserve(context, right.len(), live + capacity_bytes(&a))?;
            for &item in right { context.check_cancel()?; b.push(segment(item)?); }
            let a_tail = capacity_bytes(&a) - size_of_val(a.as_slice()) as u64;
            let result = bridge::round_clearances([&a, &b], threshold_nm, input_outer(context, live + a_tail, &b)?, context.cancel());
            result.map(Object::RoundClearances).map_err(kernel)
        }))?;
        out.write(context.publish_work(result, CONTROL)?);
        Ok(())
    }) }
}

/// Safety：有效独占上下文及一份可写不交叠报告概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_contact_info(ctx: *mut Opaque, owner: Handle, out: *mut Report) -> Status {
    // Safety：报告类别与数量成功解析后一次写入。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        macro_rules! report {
            ($value:expr, $kind:expr) => {{
                let cost = $value.cost();
                Report {
                    rows: $value.len() as u64, closed_box_pairs: cost.closed_box_pairs,
                    borrowed_bytes: cost.borrowed_bytes, peak_controlled_bytes: cost.peak_controlled_bytes,
                    result_allocation_bytes: cost.result_allocation_bytes, kind: $kind, reserved: 0,
                }
            }};
        }
        let report = match context.get(owner)? {
            Object::DiskContacts(value) => report!(value, 0),
            Object::RoundClearances(value) => report!(value, 1),
            _ => return Err(HANDLE),
        };
        out.write(report);
        Ok(())
    }) }
}

/// Safety：有效独占上下文及可写 count 个关系行的互斥输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_contact_rows(
    ctx: *mut Opaque, owner: Handle, first: u64, count: u32, out: *mut Hit,
) -> Status {
    // Safety：验证完整范围且成功组织全批之后才触及 C 输出。
    unsafe { call(ctx, |context| match context.get(owner)? {
        Object::DiskContacts(value) => write_rows(ctx, context, first, count, value.len(), out, |index| {
            let hit = value.get(index).ok_or(INTERNAL)?;
            let relation = match hit.kind {
                DiskContactKind::ExternalTangent => 0,
                DiskContactKind::Crossing => 1,
                DiskContactKind::FirstContainsSecondTangent => 2,
                DiskContactKind::SecondContainsFirstTangent => 3,
                DiskContactKind::FirstContainsSecond => 4,
                DiskContactKind::SecondContainsFirst => 5,
                DiskContactKind::Coincident => 6,
            };
            let dimension = if matches!(hit.dimension(), RegionIntersectionDimension::Point) { 0 } else { 2 };
            Ok(Hit { indices: hit.indices, relation, dimension })
        }),
        Object::RoundClearances(value) => write_rows(ctx, context, first, count, value.len(), out, |index| {
            let hit = value.get(index).ok_or(INTERNAL)?;
            let relation = match hit.kind {
                RoundSegmentClearanceKind::Less => -1,
                RoundSegmentClearanceKind::Equal => 0,
            };
            Ok(Hit { indices: hit.indices, relation, dimension: -1 })
        }),
        _ => Err(HANDLE),
    }) }
}
