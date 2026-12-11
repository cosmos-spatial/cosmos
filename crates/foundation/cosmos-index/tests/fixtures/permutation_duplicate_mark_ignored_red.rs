#![forbid(unsafe_code)]

//! 隔离 RED：故意忽略重复标记，杀死接受非双射候选的错误实现。

/// 对三项候选生成逆表；唯一故意错误是重复标记不导致拒绝。
///
/// 输入只读，来源和目标均为固定集合 `0..3`。越界或机器转换失败返回
/// `None`；重复与遗漏本应拒绝，但此替身故意接受。标记和逆表从入口起
/// 全部初始化，逆表的零值仅保证对象合法，不证明对应位置存在逆像。
/// 精确使用整数，时间 O(n)、辅助空间 O(n)，其中 n=3；不分配、不共享
/// 可变状态，结果按值返回，工作数组随调用结束释放，无外借生命周期。
fn inverse_ignoring_duplicate_mark(order: &[u64; 3]) -> Option<[u64; 3]> {
    let mut inverse = [0_u64; 3];
    let mut marks = [false; 3];

    for (new_index, &old_index) in order.iter().enumerate() {
        let old_machine = usize::try_from(old_index).ok()?;
        let marked = marks.get_mut(old_machine)?;
        // 此处故意忽略先前标记，导致重复项覆盖已有逆像且遗漏项仍为零。
        let _already_marked = core::mem::replace(marked, true);
        *inverse.get_mut(old_machine)? = u64::try_from(new_index).ok()?;
    }
    Some(inverse)
}

#[test]
fn duplicate_and_omission_must_be_rejected() {
    let order = [0, 1, 1];
    let actual = inverse_ignoring_duplicate_mark(&order);

    // 先固定错误替身的接受结果，使后续失败唯一指向缺少重复拒绝。
    assert_eq!(actual, Some([0, 2, 0]), "RED 替身必须暴露重复覆盖与遗漏");
    assert!(
        actual.is_none(),
        "重复并遗漏的候选 [0, 1, 1] 必须被拒绝；错误替身返回 {actual:?}"
    );
}
