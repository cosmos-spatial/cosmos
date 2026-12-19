use super::{QUERY_CONTROL, check_spans};
use crate::{
    abi::Handle,
    ffi::{Opaque, call, span},
    object::Object,
    query::{PROJECTION_FRAME, PROJECTION_INTERVAL},
    status::{HANDLE, LIMIT, RANGE, Status, kernel},
    views::Scalar,
};
use cosmos_api::MeasureUnit;
use std::mem::size_of;

#[repr(C)]
pub(crate) struct Projection {
    count: u64,
    frame: [Scalar; 4],
}

/// Safety：独占上下文及一条对齐可写投影概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_info(
    ctx: *mut Opaque, owner: Handle, out: *mut Projection,
) -> Status {
    // Safety：结果和范围校验成功后写回全部参数定位符及区间数。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            context.outer(0, QUERY_CONTROL + size_of::<Projection>() as u64)?;
            let count = match context.get(owner)? {
                Object::Projection(result) => result.interval_count(),
                Object::AlgebraicProjection(result) => result.interval_count(),
                _ => return Err(HANDLE),
            };
            out.write(Projection { count: count as u64,
                frame: [0, 1, 2, 3].map(|field| Scalar { owner, row: 0, table: PROJECTION_FRAME, field }) });
            Ok(())
        })
    }
}

#[repr(C)]
pub(crate) struct Interval {
    endpoints: [Scalar; 2],
    is_point: u32,
    reserved: u32,
}

/// Safety：独占上下文及对齐可写的一个闭投影区间。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_projection_interval(
    ctx: *mut Opaque, owner: Handle, row: u64, out: *mut Interval,
) -> Status {
    // Safety：只在有效结果区间上生成参数定位符。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            context.outer(0, QUERY_CONTROL + size_of::<Interval>() as u64)?;
            let Object::Projection(result) = context.get(owner)? else { return Err(HANDLE); };
            let interval = result.interval(row as usize).ok_or(RANGE)?;
            out.write(Interval {
                endpoints: [0, 1].map(|field| Scalar { owner, row, table: PROJECTION_INTERVAL, field }),
                is_point: u32::from(interval.is_point),
                reserved: 0,
            });
            Ok(())
        })
    }
}

#[repr(C)]
pub(crate) struct Measure {
    fraction_bits: u64,
    lower_words: u32,
    upper_words: u32,
    requested_width_bits: u32,
    unit: u32,
}

/// Safety：独占上下文、独占可写概要和可写字表互斥。NULL、0 只读取概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_measure_words(
    ctx: *mut Opaque, owner: Handle, unit: u32, words: *mut u32, capacity: u32, out: *mut Measure,
) -> Status {
    // Safety：先核验所有容量与路径，再依次写实际下界和上界及完整概要。
    unsafe {
        call(ctx, |context| {
            check_spans(ctx, &[span(out, 1)?])?;
            let result = match (context.get(owner)?, unit) {
                (Object::RegionMeasure(v), 1) => v.boundary_length(),
                (Object::RegionMeasure(v), 2) => v.area(),
                (Object::WireLength(v), 1) => v.length(),
                (Object::RegionMeasure(_) | Object::WireLength(_), _) => return Err(RANGE),
                _ => return Err(HANDLE),
            }.map_err(kernel)?;
            let lower_words = u32::try_from(result.lower_numerator.len()).map_err(|_| LIMIT)?;
            let upper_words = u32::try_from(result.upper_numerator.len()).map_err(|_| LIMIT)?;
            let needed = lower_words.checked_add(upper_words).ok_or(LIMIT)?;
            let control = QUERY_CONTROL + size_of::<Measure>() as u64;
            if !words.is_null() || capacity != 0 {
                if capacity < needed { return Err(RANGE); }
                check_spans(ctx, &[span(out, 1)?, span(words, capacity as usize)?])?;
                context.outer(0, control + u64::from(needed) * size_of::<u32>() as u64)?;
                if lower_words != 0 {
                    result.lower_numerator.as_ptr().copy_to_nonoverlapping(words, lower_words as usize);
                }
                if upper_words != 0 {
                    result.upper_numerator.as_ptr().copy_to_nonoverlapping(words.add(lower_words as usize), upper_words as usize);
                }
            } else {
                context.outer(0, control)?;
            }
            out.write(Measure { fraction_bits: result.fraction_bits, lower_words, upper_words,
                requested_width_bits: result.requested_width_bits,
                unit: match result.unit { MeasureUnit::Nanometre => 1, MeasureUnit::SquareNanometre => 2 },
            });
            Ok(())
        })
    }
}
