use cosmos_foundation::Result;
use core::cmp::Ordering;

/// @brief 受检比较的原地堆排序。比较可能失败或取消，原样返回。
/// @complexity 最坏 O(N log N) 次比较，O(1) 工作栈，N 为记录数。
/// 失败数组可已部分重排，只供本次调用清理；不会构成成功视图。
pub fn try_sort<T>(
    values: &mut [T],
    mut compare: impl FnMut(&T, &T) -> Result<Ordering>,
) -> Result<()> {
    for parent in (0..values.len() / 2).rev() {
        sift(values, parent, &mut compare)?;
    }
    for end in (1..values.len()).rev() {
        values.swap(0, end);
        sift(&mut values[..end], 0, &mut compare)?;
    }
    Ok(())
}

fn sift<T>(
    heap: &mut [T],
    mut parent: usize,
    compare: &mut impl FnMut(&T, &T) -> Result<Ordering>,
) -> Result<()> {
    while parent < heap.len() / 2 {
        let left = 2 * parent + 1;
        let right = left + 1;
        let child = if right < heap.len() && compare(&heap[left], &heap[right])? == Ordering::Less {
            right
        } else {
            left
        };
        if compare(&heap[parent], &heap[child])? != Ordering::Less {
            break;
        }
        heap.swap(parent, child);
        parent = child;
    }
    Ok(())
}
