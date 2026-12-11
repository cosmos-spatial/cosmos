use crate::{
    abi::{ARC_CCW, ARC_CW, CONTOUR_CLOSED, CONTOUR_OPEN, Contour, ExactContour, Fragment, SEGMENT},
    context::Context,
    status::{ALLOCATION, ARGUMENT, Result, kernel},
};
use cosmos_api::{ArcDirection, DirectedContour, DirectedFragment, FillRule, Region, WireSet,
    bridge::{self, ContourClosure}};
use std::mem::{size_of, size_of_val};

/// @brief 把平坦 C 线弧目录变成严格边界的借用。整纳米到精确几何的解释留给内核。
/// @pre 两段输入已通过数量和地址区间检查。轮廓顺序分割全部片段，材料在左。
/// @post 只在几何发布后返回，自持结果不依赖 C 输入及转换数组。
/// @complexity F 为片段数，C 为轮廓数，转接 O(F+C) 时间和空间，几何成本另计。
pub(crate) fn build(
    context: &Context,
    fragments: &[Fragment],
    contours: &[Contour],
    rule: Option<FillRule>,
    control: u64,
) -> Result<Region> {
    let source = (size_of_val(fragments) + size_of_val(contours)) as u64;
    let words = fragments.len() * size_of::<DirectedFragment>();
    let views = contours.len() * size_of::<&[DirectedFragment]>();
    context.outer(0, control + source + (words + views) as u64)?;

    partition(context, fragments.len(), contours.iter().map(|c| (c.first, c.count)))?;
    let converted = convert(context, fragments)?;
    let converted_bytes = (converted.capacity() * size_of::<DirectedFragment>()) as u64;
    context.outer(0, control + source + converted_bytes + views as u64)?;
    let mut ranges = Vec::new();
    ranges
        .try_reserve_exact(contours.len())
        .map_err(|_| ALLOCATION)?;
    let range_bytes = (ranges.capacity() * size_of::<&[DirectedFragment]>()) as u64;
    context.outer(0, control + source + converted_bytes + range_bytes)?;
    for contour in contours {
        context.check_cancel()?;
        let start = contour.first as usize;
        ranges.push(&converted[start..start + contour.count as usize]);
    }
    // 轮廓库入口自己计入两张借用表的有效长度。只补原 C 内存及实际容量差额。
    let tail = converted_bytes + range_bytes - (words + views) as u64;
    let outer = context.outer(0, control + source + tail)?;
    if let Some(rule) = rule {
        bridge::fill(&ranges, Some(rule), outer, context.cancel())
    } else {
        bridge::region(&ranges, outer, context.cancel())
    }
    .map_err(kernel)
}

/// 整纳米支撑沿用有向整片段到轮廓的适配，保留调用者声明的开闭。
pub(crate) fn wire(
    context: &Context, fragments: &[Fragment], contours: &[ExactContour], control: u64,
) -> Result<WireSet> {
    with_directed_contours(context, fragments, contours, control, |ranges, outer| {
        bridge::wire(ranges, outer, context.cancel()).map_err(kernel)
    })
}

/// 转接保留原片段重数、片段位置和声明的开闭。消费入口重计正式借用的有效长度。
pub(crate) fn with_directed_contours<T>(
    context: &Context, fragments: &[Fragment], contours: &[ExactContour], control: u64,
    consume: impl FnOnce(&[DirectedContour<'_>], u64) -> Result<T>,
) -> Result<T> {
    let source = (size_of_val(fragments) + size_of_val(contours)) as u64;
    let words = fragments.len() * size_of::<DirectedFragment>();
    let views = contours.len() * size_of::<DirectedContour<'_>>();
    context.outer(0, control + source + (words + views) as u64)?;
    partition(context, fragments.len(), contours.iter().map(|c| (c.first, c.count)))?;
    for contour in contours {
        context.check_cancel()?;
        if !matches!(contour.closure, CONTOUR_OPEN | CONTOUR_CLOSED) { return Err(ARGUMENT); }
    }
    let converted = convert(context, fragments)?;
    let converted_bytes = (converted.capacity() * size_of::<DirectedFragment>()) as u64;
    context.outer(0, control + source + converted_bytes + views as u64)?;
    let mut ranges = Vec::new();
    ranges.try_reserve_exact(contours.len()).map_err(|_| ALLOCATION)?;
    let range_bytes = (ranges.capacity() * size_of::<DirectedContour<'_>>()) as u64;
    context.outer(0, control + source + converted_bytes + range_bytes)?;
    for contour in contours {
        context.check_cancel()?;
        let first = contour.first as usize;
        ranges.push(DirectedContour {
            fragments: &converted[first..first + contour.count as usize],
            closure: if contour.closure == CONTOUR_CLOSED { ContourClosure::Closed } else { ContourClosure::Open },
        });
    }
    let tail = converted_bytes + range_bytes - (words + views) as u64;
    consume(&ranges, context.outer(0, control + source + tail)?)
}

pub(crate) fn partition(context: &Context, length: usize, contours: impl Iterator<Item = (u32, u32)>) -> Result<()> {
    let mut end = 0;
    for (first, count) in contours {
        context.check_cancel()?;
        if first as usize != end || count == 0 {
            return Err(ARGUMENT);
        }
        end += count as usize;
        if end > length {
            return Err(ARGUMENT);
        }
    }
    if end != length { return Err(ARGUMENT); }
    Ok(())
}

fn convert(context: &Context, fragments: &[Fragment]) -> Result<Vec<DirectedFragment>> {
    for item in fragments {
        context.check_cancel()?;
        if !matches!(item.kind, SEGMENT | ARC_CCW | ARC_CW) { return Err(ARGUMENT); }
    }
    let mut converted = Vec::new();
    converted.try_reserve_exact(fragments.len()).map_err(|_| ALLOCATION)?;
    for &item in fragments {
        context.check_cancel()?;
        converted.push(fragment(item));
    }
    Ok(converted)
}

fn fragment(item: Fragment) -> DirectedFragment {
    let start = item.start.into();
    let end = item.end.into();
    match item.kind {
        SEGMENT => DirectedFragment::Segment { start, end },
        kind => DirectedFragment::Arc {
            start,
            end,
            center: item.center.into(),
            direction: if kind == ARC_CCW {
                ArcDirection::Counterclockwise
            } else {
                ArcDirection::Clockwise
            },
        },
    }
}
