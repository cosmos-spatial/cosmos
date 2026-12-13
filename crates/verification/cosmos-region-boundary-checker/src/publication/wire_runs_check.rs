//! 把实际目录拆成按线性位置排列的区间，以原有向经过的终点复核接点覆盖。
use super::wire_runs::Query;
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};

struct Pieces<'a> {
    words: &'a [u64],
    cells: usize,
    wrapped: bool,
}

impl Pieces<'_> {
    fn len(&self) -> usize { self.words.len()/2 + usize::from(self.wrapped) }

    /// 仅跨缝的首条记录可拆为首片和尾片，其余记录次序不变。
    fn at(&self, i: usize) -> (usize,usize) {
        if self.wrapped {
            if i == 0 { return (0, self.words[1] as usize); }
            if i == self.words.len()/2 { return (self.words[0] as usize, self.cells-1); }
        }
        (self.words[2*i] as usize, self.words[2*i+1] as usize)
    }
}

/// @brief 检查首末号、正序、不可再合并，并逐位置检查入选和覆盖等价。
/// @pre 已核非空轮廓。原始每行两端均有真实归属。
/// @post 空目录也须证明所有位置都未选中。不得遗漏孤点或把缺点的环签发为整圈。
/// @complexity 线性次原行读取，常数暂存。按每个目录片和原行观察取消。
pub(super) fn check(q: &Query<'_>, words: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    require(words.len()%2 == 0)?;
    let wrapped = !words.is_empty() && words[0] > words[1];
    require(!wrapped || q.closed)?;
    let parts = Pieces { words, cells: q.cells, wrapped };
    let mut prev = None;
    for i in 0..parts.len() {
        observe(cancel)?;
        let (a,b) = parts.at(i);
        require(a <= b && b < q.cells)?;
        if let Some(end) = prev { require(end+1 < a)?; }
        prev = Some(b);
    }
    if q.closed && !wrapped && parts.len()>1 {
        require(parts.at(0).0 != 0 || prev != Some(q.cells-1))?;
    }
    let mut i = 0;
    let mut test = |cell,hit| -> Result<()> {
        if i == parts.len() { return require(!q.scope.includes(hit)); }
        let (a,b) = parts.at(i);
        require(cell <= b && (a <= cell) == q.scope.includes(hit))?;
        if cell == b { i+=1; }
        Ok(())
    };
    // 除开放起点外，每个偶数位置均从原前驱的终点读取，与构造所读的后继起点相对。
    let at = if q.closed {
        q.order.get(q.rows.end-1).ok_or_else(rejected)?.endpoints[1]
    } else {
        q.order.get(q.rows.start).ok_or_else(rejected)?.endpoints[0]
    };
    test(0,at)?;
    for (k,id) in q.rows.clone().enumerate() {
        observe(cancel)?;
        let row = q.order.get(id).ok_or_else(rejected)?;
        test(2*k+1,row.location)?;
        if 2*k+2 < q.cells { test(2*k+2,row.endpoints[1])?; }
    }
    require(i == parts.len())
}
