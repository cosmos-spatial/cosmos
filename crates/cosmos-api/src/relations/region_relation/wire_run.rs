use super::WireSourceJunction;
use core::ops::Range;

/// 轮廓参数域中满足材料位置条件的一个极大连通部分。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireSourceRun<'a> {
    /// 只有一个接点。保留该次经过的邻接和接点命中的全部原边。
    Point { at: WireSourceJunction<'a> },
    /// 按真实走向的正长部分。范围均为本次经过目录的全局行号。
    Span {
        /// 非空。用首行起点及最后一段范围的末行终点确定几何两端。
        first: Range<usize>,
        /// 越过闭合接缝后若还有正长经过，继续读取这个非空范围。
        second: Option<Range<usize>>,
        start_included: bool,
        end_included: bool,
    },
    /// 整条闭合轮廓均入选，包括接缝和每个接点。
    Cycle { rows: Range<usize> },
}
