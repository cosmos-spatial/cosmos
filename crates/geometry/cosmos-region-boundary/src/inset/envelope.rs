use super::{Cut, Exact, Line, line::invariant};
use cosmos_foundation::Result;
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

/// 以横坐标递增顺序排列的包络活动支。每个相邻交点是有限断点。
pub struct Envelope<'l> {
    lines: BudgetedScratch<'l, Line>,
    length: usize,
}

impl Envelope<'_> {
    pub fn as_slice(&self) -> &[Line] { &self.lines.as_slice()[..self.length] }
}

/// @brief 以有理斜率排序、精确断点单调栈生成一侧包络。
/// @pre 所有线均为同一非竖侧半平面；源和暂存归当前调用同一账目。
/// @complexity n 条线排序 O(n log n)，至多 n 次压栈和弹栈。空间 O(n)。
pub fn build_envelope<'l>(
    source: &mut [Line], upper: bool, r: u32, ledger: &'l ResourceLedger, exact: &mut Exact<'_, '_>,
) -> Result<Envelope<'l>> {
    let slope = |a: Line, b: Line| {
        let order = a.slope_order(b);
        if upper { order.reverse() } else { order }
    };
    try_sort(source, |a, b| {
        exact.observe()?;
        Ok(slope(*a, *b))
    })?;
    // 先在同斜率组留下最强截距。同几何并列由整数词选择固定代表。
    let mut used = 0;
    for i in 0..source.len() {
        exact.observe()?;
        let line = source[i];
        if used == 0 || slope(source[used - 1], line) != Ordering::Equal {
            source[used] = line;
            used += 1;
            continue;
        }
        let old = source[used - 1];
        let order = line.intercept_order(old, r, exact)?;
        let stronger = if upper { order == Ordering::Less } else { order == Ordering::Greater };
        if stronger || (order == Ordering::Equal && line.parts() < old.parts()) {
            source[used - 1] = line;
        }
    }
    // 定容缓冲的前缀由独立游标约束。弹栈只移动游标，旧后缀不会进入证书。
    let mut lines = BudgetedScratch::try_allocate(ledger, used)?;
    let mut length = 0;
    for &line in &source[..used] {
        exact.observe()?;
        while length >= 2 {
            let [a, b] = [lines.as_slice()[length - 2], lines.as_slice()[length - 1]];
            let before = Cut::Crossing(a, b).x(r)?;
            let after = Cut::Crossing(b, line).x(r)?;
            if exact.compare(before, after)? == Ordering::Less { break; }
            length -= 1;
        }
        if let Some(slot) = lines.as_mut_slice().get_mut(length) { *slot = line; }
        else { lines.push(line)?; }
        length += 1;
    }
    if length == 0 { return Err(invariant()); }
    // 保留缓冲并以有效长度借用，临时容量持续计费至实际归还。
    Ok(Envelope { lines, length })
}
