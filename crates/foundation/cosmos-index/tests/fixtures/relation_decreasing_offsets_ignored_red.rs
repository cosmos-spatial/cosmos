#![forbid(unsafe_code)]

//! 隔离 RED：故意遗漏中间边界单调性，暴露错误接受倒置行区间。

/// 只检查关系表的长度、首尾、边界范围和目标范围，故意遗漏相邻边界顺序。
///
/// 输入为只读、完整初始化的整数切片；`source_len` 和 `target_len` 分别是
/// 源域及目标域长度。机器转换或加法不可表示、已检查条件不成立时返回
/// `false`；`true` 仅表示这个错误替身接受，不能作为关系结构检查证据。
/// 整数比较精确；时间 O(n+L)、额外空间 O(1)，其中 n 是源域长度、L 是
/// targets 长度。不分配、不修改输入、无共享状态；切片借用不逃出本次调用。
/// 该替身不提供域身份、取消或生产视图，仅隔离遗漏单调性的错误方向。
fn accepts_without_intermediate_monotonicity(
    source_len: u64,
    target_len: u64,
    offsets: &[u64],
    targets: &[u64],
) -> bool {
    let Some(needed64) = source_len.checked_add(1) else {
        return false;
    };
    let Ok(needed) = usize::try_from(needed64) else {
        return false;
    };
    let Ok(total) = u64::try_from(targets.len()) else {
        return false;
    };
    if offsets.len() != needed
        || offsets.first() != Some(&0)
        || offsets.last() != Some(&total)
    {
        return false;
    }
    for &boundary in offsets {
        if boundary > total {
            return false;
        }
    }
    for &target in targets {
        if target >= target_len {
            return false;
        }
    }
    // 故意不比较相邻 offsets，因而允许中间行区间倒置。
    true
}

#[test]
fn decreasing_intermediate_offset_must_be_rejected() {
    let offsets = [0_u64, 2, 1, 3];
    let targets = [0_u64, 1, 2];
    let accepted = accepts_without_intermediate_monotonicity(3, 3, &offsets, &targets);

    // 独立手列反例：第二行是 [2,1)，起点大于终点；应拒绝由此直接确定，
    // 不调用替身或另一个相同扫描过程生成预期结论。
    assert!(
        !accepted,
        "下降边界 [0, 2, 1, 3] 必须被拒绝；错误替身返回 {accepted}"
    );
}
