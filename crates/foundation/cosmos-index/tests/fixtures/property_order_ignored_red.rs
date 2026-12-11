#![forbid(unsafe_code)]

//! 隔离 RED：故意忽略排列，暴露标量属性被原序复制的错误迁移。

/// 原序复制四个标量，故意不按新位置到旧位置的排列迁移。
///
/// 输入为完整初始化的固定数组，`values` 包含精确的 u64 标量，`order`
/// 的方向为新位置到旧位置。此替身故意忽略 `order`，结果始终等于输入
/// 原序，不具有生产迁移合同。0 和 u64::MAX 都是普通值，不作特殊解释。
/// 时间 O(n)、返回数组空间 O(n)，其中 n=4；无额外工作数组，不分配、
/// 不修改输入、无共享状态。输入借用不逃出调用，结果按值独立返回。
/// 此处不提供域身份、取消或生产视图，仅隔离忽略排列的错误方向。
fn migrate_ignoring_order(values: &[u64; 4], _order: &[u64; 4]) -> [u64; 4] {
    *values
}

#[test]
fn non_self_inverse_order_must_migrate_scalar_values() {
    let values = [0_u64, 7, u64::MAX, 11];
    let order = [2_u64, 0, 3, 1];
    let actual = migrate_ignoring_order(&values, &order);

    // 独立手列：新位置 0/1/2/3 分别取得旧位置 2/0/3/1 的值。
    // 预期不调用替身或另一套迁移过程生成；该排列的逆为 [1,3,0,2]。
    let expected = [u64::MAX, 0, 11, 7];
    assert_eq!(
        actual, expected,
        "非自逆排列 [2, 0, 3, 1] 必须迁移标量值；错误替身原序复制"
    );
}
