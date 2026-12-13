use super::{CONTROL, Opaque, call, disjoint, span};
use crate::{
    abi::{Handle, Rational},
    context::Context,
    object::Object,
    status::{HANDLE, LIMIT, RANGE, Result, Status},
    views::{self, DistanceNode, DistancePair, Edge, Scalar, Shape, scalar},
};
use cosmos_api::{AlgebraicMetricExpression, bridge};
use std::mem::size_of;

fn output<T>(ctx: *mut Opaque, out: *mut T) -> Result<()> {
    disjoint(&span(ctx.cast::<Context>(), 1)?, &span(out, 1)?)
}

/// Safety：独占上下文及一份对齐可写对象概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_shape(ctx: *mut Opaque, owner: Handle, out: *mut Shape) -> Status {
    // Safety：先检查输出位置及对象身份，然后一次写入完整概要。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            context.outer(0, CONTROL)?;
            out.write(views::shape(context.get(owner)?)?);
            Ok(())
        })
    }
}

/// Safety：独占上下文及两份对齐可写的按值标量定位记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_exact_point(
    ctx: *mut Opaque, owner: Handle, row: u64, out: *mut [Scalar; 2],
) -> Status {
    // Safety：点索引验证后一次交付两个定位符，结果不持有 Rust 地址。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            context.outer(0, CONTROL)?;
            views::exact_point(context.get(owner)?, row as usize)?;
            out.write([0, 1].map(|field| Scalar { owner, row, table: views::ENDPOINT, field }));
            Ok(())
        })
    }
}

/// Safety：独占上下文及一份对齐可写的精确边。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_exact_edge(
    ctx: *mut Opaque, owner: Handle, row: u64, out: *mut Edge,
) -> Status {
    // Safety：索引、对象类别及完整字段读取均成功后才写一条边。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            let outer = context.outer(0, CONTROL + 8 * size_of::<bridge::ExactEdge<'_>>() as u64)?;
            out.write(views::edge(context.get(owner)?, owner, row, outer)?);
            Ok(())
        })
    }
}

fn scalar_control(location: Scalar) -> u64 {
    let base = CONTROL + 8 * size_of::<bridge::ExactEdge<'_>>() as u64;
    if location.table == views::wire_visits::TABLE { base + views::wire_visits::VISIT_CONTROL } else { base }
}

/// Safety：独占上下文及一份对齐可写的标量解释头。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scalar_info(
    ctx: *mut Opaque, location: Scalar, out: *mut scalar::Info,
) -> Status {
    // Safety：对象和字段检查通过后按值写输出。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            context.outer(0, scalar_control(location))?;
            let value = views::scalar(context.get(location.owner)?, location)?;
            out.write(scalar::info(value));
            Ok(())
        })
    }
}

/// Safety：独占上下文、可写元数据及可写字表彼此不重叠。空字指针允许只询问长度。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_scalar_words(
    ctx: *mut Opaque, location: Scalar, part: u32, index: u32,
    words: *mut u32, capacity: u32, out: *mut Rational,
) -> Status {
    // Safety：预验容量、地址和归属之后，只复制实际有效字并写一条元数据。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            let control = scalar_control(location);
            if location.table == views::wire_visits::TABLE { context.outer(0, control)?; }
            let value = views::scalar(context.get(location.owner)?, location)?;
            let coefficient = scalar::coefficient(value, part, index as usize)?;
            let [numerator, denominator] = coefficient.words();
            let numerator_words = u32::try_from(numerator.len()).map_err(|_| LIMIT)?;
            let denominator_words = u32::try_from(denominator.len()).map_err(|_| LIMIT)?;
            let needed = numerator_words.checked_add(denominator_words).ok_or(LIMIT)?;
            if !words.is_null() || capacity != 0 {
                if capacity < needed { return Err(RANGE); }
                let target = span(words, capacity as usize)?;
                disjoint(&target, &span(ctx.cast::<Context>(), 1)?)?;
                disjoint(&target, &span(out, 1)?)?;
                context.outer(0, control + u64::from(needed) * size_of::<u32>() as u64)?;
                numerator.as_ptr().copy_to_nonoverlapping(words, numerator.len());
                denominator.as_ptr().copy_to_nonoverlapping(words.add(numerator.len()), denominator.len());
            } else {
                context.outer(0, control)?;
            }
            out.write(Rational { sign: coefficient.sign, numerator_words, denominator_words });
            Ok(())
        })
    }
}

/// Safety：独占上下文及一个可写的自持量测结果目录概要。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_distance_pair(
    ctx: *mut Opaque, owner: Handle, out: *mut DistancePair,
) -> Status {
    // Safety：发布表达式由现有冻结对象读取，只提交完整记录。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            let Object::Distance(value) = context.get(owner)? else { return Err(HANDLE); };
            context.outer(0, CONTROL)?;
            let [lx, ly] = value.left();
            let [rx, ry] = value.right();
            let roots = [value.squared_distance(), lx, ly, rx, ry].map(|v| v.expression_roots());
            out.write(DistancePair { roots, nodes: value.expression_count(), reserved: 0 });
            Ok(())
        })
    }
}

/// Safety：独占上下文及一条对齐可写的表达式记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_distance_node(
    ctx: *mut Opaque, owner: Handle, index: u32, out: *mut DistanceNode,
) -> Status {
    // Safety：发布目录按原拓扑序读节点，无任何部分输出。
    unsafe {
        call(ctx, |context| {
            output(ctx, out)?;
            let Object::Distance(value) = context.get(owner)? else { return Err(HANDLE); };
            context.outer(0, CONTROL)?;
            let absent = u32::MAX;
            let (kind, left, right) = match value.squared_distance().expression(index).ok_or(RANGE)? {
                AlgebraicMetricExpression::Rational(_) => (0, absent, absent),
                AlgebraicMetricExpression::Add(a, b) => (1, a, b),
                AlgebraicMetricExpression::Subtract(a, b) => (2, a, b),
                AlgebraicMetricExpression::Multiply(a, b) => (3, a, b),
                AlgebraicMetricExpression::Sqrt(a) => (4, a, absent),
            };
            let coefficient = if kind == 0 {
                Scalar { owner, row: u64::from(index), table: views::METRIC, field: 0 }
            } else {
                Scalar::default()
            };
            out.write(DistanceNode { kind, left, right, reserved: 0, coefficient });
            Ok(())
        })
    }
}
