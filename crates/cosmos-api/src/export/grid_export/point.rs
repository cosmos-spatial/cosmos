/// 精确点或端点出现的定位信息。索引属于对应的导出输入。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GridPointSource {
    Point(usize),
    EdgeEndpoint { edge: usize, end: usize },
    WireSubintervalEndpoint { edge: usize, subinterval: usize, end: usize },
}

/// 网格上的一次点出现。相同格号的记录保持独立，可按精确同点组辨别身份。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GridPoint {
    pub grid: [i64; 2],
    pub source: GridPointSource,
    /// 指向本导出中同一真实点的首次出现记录。
    pub exact_point: usize,
    /// 当前格点上还有其他不同的真实点。
    pub merged: bool,
}
