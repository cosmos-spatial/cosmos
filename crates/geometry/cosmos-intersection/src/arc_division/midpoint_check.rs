//! 直接核对原圆、严格开弧与中点垂直平分关系。

use super::{
    arc,
    complex_table::{AlgebraWork, ComplexTable, array_mut, point_basis, slots},
    location,
};
use crate::{
    FragmentPointLocation, PointInput, QualifiedFragment, overlap_preflight::observe,
    point_components::decompose,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticComparisonCapacity, RadicalTable,
    field_integer,
};
use core::cmp::Ordering;

/// 直接检查 m·(S−T)=0、精确原圆关联及严格有向开弧归属。
/// 两个端点和候选可贡献三个相关正根，真实零由有限根式符号决定。
/// 不使用构造者的 W、开方成果或选择分支，结果仅验证局部关系。
/// 96 个有理槽依次为换基 4、偏移 1、四组复数 64、点积 8、乘加 6、符号 13。
/// 固定次数有理算术按真实位长受检，时间保守 O(L³)，初始化独占暂存 O(L) 位。
/// 合法点的错误归属返回 false。非法输入、容量不足和取消独立返回。
pub fn verify_arc_midpoint(
    source: QualifiedFragment<'_, '_, '_>,
    point: PointInput<'_, '_, '_>,
    storage: &mut FieldStorage<'_, 96>,
    comparison: (&mut [u32], &QuadraticComparisonCapacity),
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    let input = arc(source)?;
    if location(source, &input, point, comparison, cancel)? != FragmentPointLocation::Interior {
        return Ok(false);
    }
    let (prefix, rest) = storage.slots.split_at_mut(5);
    let (coordinates, rest) = rest.split_at_mut(64);
    let (dot, rest) = rest.split_at_mut(8);
    let (work, sign) = rest.split_at_mut(6);
    let [s, t, m, ratio, tmp] = array_mut(prefix)?;
    let mut scratch = AlgebraWork {
        ops: FieldArithmetic {
            workspace: &mut storage.arithmetic,
            cancel,
        },
        products: array_mut(work)?,
        sign: array_mut(sign)?,
    };
    let [first, second] = input.endpoints;
    let p = [
        decompose(first, s.reborrow(), ratio.reborrow(), &mut scratch.ops)?,
        decompose(second, t.reborrow(), ratio.reborrow(), &mut scratch.ops)?,
        decompose(point, m.reborrow(), ratio.reborrow(), &mut scratch.ops)?,
    ];
    let z = field_integer(IntegerSign::Zero, &[], cancel)?;
    let (roots, masks, k) = point_basis(&p, &z, cancel)?;
    let roots = &roots[..k];
    let mut chunks = coordinates.chunks_exact_mut(16);
    let mut make = || ComplexTable::new(chunks.next().expect("四组核对复坐标已分区"), k);
    let [mut s, mut t, mut m, mut difference] = [make()?, make()?, make()?, make()?];
    let center = [input.circle.h, input.circle.k];
    for (i, table) in [&mut s, &mut t, &mut m].into_iter().enumerate() {
        table.point(&p[i], center, masks[i], false, tmp, &mut scratch.ops)?;
    }
    difference
        .re
        .sum(&s.re, &t.re, true, tmp, &mut scratch.ops)?;
    difference
        .im
        .sum(&s.im, &t.im, true, tmp, &mut scratch.ops)?;
    let mut dot = RadicalTable::new(slots(dot)?, k)?;
    dot.pair_products(
        [(&m.re, &difference.re), (&m.im, &difference.im)],
        false,
        roots,
        scratch.products,
        &mut scratch.ops,
    )?;
    Ok(scratch.sign(&dot, roots)? == Ordering::Equal)
}
