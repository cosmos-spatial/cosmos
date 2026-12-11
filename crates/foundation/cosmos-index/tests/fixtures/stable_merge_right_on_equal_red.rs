#![forbid(unsafe_code)]

//! 隔离 RED：固定数组归并在等键时故意取右，以杀死遗漏稳定性的实现。

/// 返回五项输入的索引排列；唯一故意错误是等键时选择右侧原位置。
///
/// 输入只读且覆盖全部 u64 值，比较精确，不使用浮点容差。每轮来源和目标
/// 均为完全初始化的固定数组；归并每次恰好消费一项，保留全排列和键非降序。
/// 五项规模固定，采用自底向上归并的时间 O(n log n)、额外空间 O(n)，其中
/// n=5；不分配、不共享可变状态，所有数组随调用结束释放，无外借结果。
fn merge_right_on_equal(keys: &[u64; 5]) -> [usize; 5] {
    let mut order = [0, 1, 2, 3, 4];
    let mut scratch = [0; 5];
    let n = order.len();
    let mut width = 1;

    while width < n {
        let mut start = 0;
        while start < n {
            let mid = start + width.min(n - start);
            let end = mid + width.min(n - mid);
            let mut left = start;
            let mut right = mid;
            for destination in start..end {
                // 此处故意使用严格小于：相等时取右，破坏跨 run 的原位置顺序。
                let take_left = left < mid
                    && (right == end || keys[order[left]] < keys[order[right]]);
                if take_left {
                    scratch[destination] = order[left];
                    left += 1;
                } else {
                    scratch[destination] = order[right];
                    right += 1;
                }
            }
            start = end;
        }
        core::mem::swap(&mut order, &mut scratch);
        width = if width >= n - width { n } else { width + width };
    }
    order
}

#[test]
fn equal_keys_preserve_source_order() {
    let keys = [3, 1, 3, 2, 1];
    let actual = merge_right_on_equal(&keys);

    // 先排除覆盖或键序失败，最后的差异才能唯一指向等键稳定性。
    let mut seen = [false; 5];
    for index in actual {
        let flag = seen.get_mut(index).expect("归并索引必须处于来源范围");
        assert!(!*flag, "归并索引不得重复");
        *flag = true;
    }
    assert!(seen.into_iter().all(|present| present), "归并必须完整覆盖来源");
    assert!(actual.windows(2).all(|pair| keys[pair[0]] <= keys[pair[1]]),
        "归并键必须非降序");
    assert_eq!(
        actual,
        [1, 4, 3, 0, 2],
        "等键项必须保持原位置递增"
    );
}
