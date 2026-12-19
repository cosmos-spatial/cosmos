use super::{CancellationToken, Result, capacity, observe, rejected};
use cosmos_intersection::{try_sort, visit_ranked_closed_boxes};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 每轴两端以 2^24 为共同分母。首端不变，末端已加共享阈值。
pub type Bounds = [[i128; 2]; 2];

/// @brief 合并一件非空材料所有真边的有向外包，按阈值仅向正侧扩大。
/// @pre 每轴的 None 表示原坐标不能可靠写入定点字，保守覆盖整个可编码范围。
/// @post 只要原盒某轴间隙不大于阈值，扩大后该轴投影必有交。未知轴与任意轴有交。
/// @complexity E 条真边，时间 O(E)，常数暂存。借用逐边结束，错误不返回半个盒。
pub fn enclosing(
    count: usize, radius: u64, cancel: CancellationToken<'_>,
    mut read: impl FnMut(usize) -> Result<[Option<[i64; 2]>; 2]>,
) -> Result<Bounds> {
    if count == 0 { return Err(rejected()); }
    let mut axes = [[i128::MAX, i128::MIN]; 2];
    for i in 0..count {
        observe(cancel)?;
        for (axis, edge) in axes.iter_mut().zip(read(i)?) {
            let [a, b] = edge.unwrap_or([i64::MIN, i64::MAX]);
            if a > b { return Err(rejected()); }
            axis[0] = axis[0].min(i128::from(a));
            axis[1] = axis[1].max(i128::from(b));
        }
    }
    for axis in &mut axes { axis[1] += i128::from(radius) << 24; }
    Ok(axes)
}

/// 端点序号为 2i 和 2i+1，采用非空材料紧凑序。端点秩从一开始。
pub struct Orders<'l> {
    events: BudgetedScratch<'l, usize>,
    ranks: BudgetedScratch<'l, usize>,
}

fn zeros<'l>(ledger: &'l ResourceLedger, n: usize, cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, usize>> {
    let mut buffer = BudgetedScratch::try_allocate(ledger, n)?;
    for _ in 0..n {
        observe(cancel)?;
        buffer.push(0)?;
    }
    Ok(buffer)
}

impl<'l> Orders<'l> {
    /// @brief 同坐标的低端全部先于高端，保留贴边和恰等距候选。
    /// @pre 闭盒与原始对象的映射由调用者同步保持。排序和树均在同一受控账中。
    /// @complexity 时间 O(N log(N+1))，存储 O(N)。取消与容量错误原样返回。
    pub fn build(boxes: &[Bounds], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let count = boxes.len().checked_mul(2).ok_or_else(capacity)?;
        let mut events = BudgetedScratch::try_allocate(ledger, count.checked_mul(2).ok_or_else(capacity)?)?;
        for _ in 0..2 {
            for end in 0..count {
                observe(cancel)?;
                events.push(end)?;
            }
        }
        for (axis, order) in events.as_mut_slice().chunks_mut(count.max(1)).enumerate() {
            let key = |end: usize| (boxes[end / 2][axis][end % 2], end % 2, end);
            try_sort(order, |&a, &b| { observe(cancel)?; Ok(key(a).cmp(&key(b))) })?;
        }
        let mut ranks = zeros(ledger, count, cancel)?;
        for (i, &end) in events.as_slice()[count..].iter().enumerate() {
            observe(cancel)?;
            ranks.as_mut_slice()[end] = i + 1;
        }
        Ok(Self { events, ranks })
    }

    pub fn axes(&self) -> (&[usize], &[usize], &[usize]) {
        let (x, y) = self.events.as_slice().split_at(self.ranks.as_slice().len());
        (x, y, self.ranks.as_slice())
    }

    /// @brief 扫描 X，在活动 Y 树中只展开可能相交的分支。回调接收紧凑号 i<j。
    /// @complexity B 个交盒对，O((N+B) log(N+1)) 时间、O(N) 暂存，不保留回调。
    pub fn visit(
        &self, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
        mut emit: impl FnMut([usize; 2]) -> Result<()>,
    ) -> Result<usize> {
        let (x, y, ranks) = self.axes();
        let nodes = x.len().checked_next_power_of_two().and_then(|n| n.checked_mul(2)).ok_or_else(capacity)?;
        let mut tree = zeros(ledger, nodes, cancel)?;
        visit_ranked_closed_boxes([y, x], |i| [ranks[2*i], ranks[2*i+1]],
            tree.as_mut_slice(), cancel, |_, pair| emit(pair))
    }
}
