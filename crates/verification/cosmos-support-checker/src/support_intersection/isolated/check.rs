use super::payload::ContactPayload;
use crate::{
    CheckedEventEmbedding, SupportPoint, SupportRational, complete_events::slots,
    error::{observe, rejected, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;
use core::mem::discriminant;

/// @brief 逐顶点核对实际冻结目录，禁止漏点、误点、重复或损坏的记录边界。
/// @pre 独立嵌入检查已绑定两份输入的全部开放单片段轮廓，split 为第一侧轮廓数。
/// @post 目录逐项等于两侧都到达且无共同入射开边的事件点，继承已核事件的精确严格字典序。
/// @complexity O(V+E+J+W) 时间和 O(V) 标记槽，V 为顶点数、E 为边数、J 为边来源数、
/// W 为实际核对的坐标幅值字数。
pub(super) fn verify(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    split: usize,
    frozen: ContactPayload<'_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let events = checked.events();
    let mut marks = slots(ledger, events.point_count(), cancel)?;
    // 各原始发生由非零边完整铺回。闭片段每个事件点至少是该来源一条原子边的端点。
    // 逐边读取已经核实的来源及端点，完全绕开 Producer 的点来源链。
    for edge in 0..events.edge_count() {
        observe(cancel)?;
        let mut covered = [false; 2];
        for (source, _) in events.edge_sources(edge).ok_or_else(rejected)? {
            observe(cancel)?;
            let original = events.source(source).ok_or_else(rejected)?.contour();
            covered[usize::from(original >= split)] = true;
        }
        let common = covered[0] && covered[1];
        for vertex in events.edge(edge).ok_or_else(rejected)?.endpoints() {
            let [left, right, incident_common] = marks.as_mut_slice().get_mut(vertex).ok_or_else(rejected)?;
            *left |= covered[0];
            *right |= covered[1];
            *incident_common |= common;
        }
    }

    let mut row = 0;
    for (vertex, &[left, right, incident_common]) in marks.as_slice().iter().enumerate() {
        observe(cancel)?;
        if left && right && !incident_common {
            let expected = events.point(vertex).ok_or_else(rejected)?;
            verify_point(frozen.point(row)?, SupportPoint::from_intersection(&expected), cancel)?;
            row += 1;
        }
    }
    require(row == frozen.count && (row != 0 || frozen.words.is_empty()))
}

pub(crate) fn verify_point(actual: SupportPoint<'_>, expected: SupportPoint<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    // 精确数值已由嵌入检查认证；复制合同逐项比对数值表示，拒绝变更分支或幅值的载荷。
    for (actual, expected) in actual.0.into_iter().zip(expected.0) {
        verify_rational(actual.center, expected.center, cancel)?;
        match (actual.radical, expected.radical) {
            (None, None) => (),
            (Some((a, v)), Some((b, w))) => {
                require(discriminant(&a) == discriminant(&b))?;
                verify_rational(v, w, cancel)?;
            }
            _ => return Err(rejected()),
        }
    }
    Ok(())
}

pub(crate) fn verify_rational(
    actual: SupportRational<'_>,
    expected: SupportRational<'_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    require(discriminant(&actual.sign) == discriminant(&expected.sign))?;
    for (actual, expected) in [
        (actual.numerator, expected.numerator),
        (actual.denominator, expected.denominator),
    ] {
        require(actual.len() == expected.len())?;
        for (actual, expected) in actual.chunks(256).zip(expected.chunks(256)) {
            observe(cancel)?;
            require(actual == expected)?;
        }
    }
    Ok(())
}
