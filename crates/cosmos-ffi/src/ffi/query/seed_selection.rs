//! 在本次输入区域上整体定位与选面。C 调用方只提供原坐标，不传分量号。
use super::{QUERY_CONTROL, capacity_bytes, check_spans, points};
use crate::{
    abi::{Handle, MAX_POINTS, Point},
    ffi::{Opaque, span, with_input, work},
    object::Object,
    status::{ARGUMENT, INTERNAL, LIMIT, Result, Status, kernel},
};
use cosmos_api::{AlgebraicRegion, RegionSeedSelection as Seeds, bridge};
use std::mem::{size_of, size_of_val};

const CONTROL: u64 = QUERY_CONTROL + size_of::<(
    [Result<Object>; 3], [Seeds<'static>; 6], [Vec<cosmos_api::Point>; 4],
    [Result<AlgebraicRegion>; 4], [Handle; 4], [usize; 16],
)>() as u64;

/// @brief 按给定点选择同一普通或代数区域的分量，交付独立代数区域。
/// @post 全填不带点，其他请求允许空数组。点不适用、取消或失败时保持原区域和输出。
/// @complexity 整批一次定位及两次单侧排列，另计候选、命中、位长和线性转换。
/// Safety：创建线程串行独占存活上下文，非空输入为单一分配内连续只读的 count 个点，
/// 已完整初始化。输出须独占可写一个句柄。各段对齐，彼此及与上下文、内部存储分离至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_select_region_at_points(
    ctx: *mut Opaque, region: Handle, mode: u32, input: *const Point, count: u32, out: *mut Handle,
) -> Status {
    // Safety：先核模式、长度、跨度、身份与工作集，再把只读点切片限于回调。成功入槽后单次写回。
    unsafe {
        work(ctx, |context| {
            if mode > 4 || (mode == 4 && count != 0) { return Err(ARGUMENT); }
            let count = count as usize;
            if count > MAX_POINTS { return Err(LIMIT); }
            let raw = span(input, count)?;
            let live = CONTROL + raw.len() as u64 + size_of::<Handle>() as u64;
            check_spans(ctx, &[raw, span(out, 1)?])?;
            let object = context.get(region)?;
            let material = object.region_ref()?;
            context.has_room()?;
            context.outer(0, live)?;
            let selected = with_input(input, count, |input| {
                let values = points(context, input, live)?;
                let request = match mode {
                    0 => Seeds::Interiors(&values),
                    1 => Seeds::Closed(&values),
                    2 => Seeds::Holes(&values),
                    3 => Seeds::FillHoles(&values),
                    4 => Seeds::FillAllHoles,
                    _ => return Err(ARGUMENT),
                };
                let tail = capacity_bytes(&values).checked_sub(size_of_val(values.as_slice()) as u64).ok_or(INTERNAL)?;
                let outer = context.outer(object.borrowed(None)?, live.checked_add(tail).ok_or(LIMIT)?)?;
                bridge::select_region_at_points(material, request, outer, context.cancel()).map_err(kernel)
            })?;
            out.write(context.publish_work(Object::AlgebraicRegion(selected), live)?);
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::ffi::test_context::Opened;
    use super::*;
    use crate::status::BUDGET;
    use cosmos_api::Region;

    #[test]
    fn selection_refuses_a_short_budget_without_changing_the_output() {
        let mut context = Opened::new();
        let value = Region::rectangle([0,0], [4,4]).unwrap();
        let region = context.with(|live| live.publish_work(Object::Region(value), 0).unwrap());
        let input = [Point { x: 1, y: 1 }];
        let mut out = 89;
        // C 输入、输出与整批转换恰好获准，选面流程仍须为原生控制和工作表留出空间。
        context.with(|live| live.leave_test_budget(CONTROL + size_of::<(Point, Handle)>() as u64 + size_of::<cosmos_api::Point>() as u64));
        // Safety：创建线程独占上下文。输出和单点输入分离，位于各自完整有效的对象内。
        let rc = unsafe {
            cosmos_v1_select_region_at_points(
                context.raw(), region, 0, input.as_ptr(), 1, &mut out,
            )
        };
        assert_eq!(rc, BUDGET);
        assert_eq!(out, 89);
        context.with(|live| live.release(region).unwrap());
    }
}
