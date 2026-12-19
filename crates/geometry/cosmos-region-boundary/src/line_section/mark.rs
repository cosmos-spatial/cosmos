//! 单个载体根在正法向一侧的作用。仅生成路径消费穿越状态。
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Mark {
    /// 在载圆上而在闭弧外，保留根作为完整性依据。
    Outside,
    /// 属于闭集，正侧穿越数为偶数。
    Contact,
    /// 正侧穿越数为奇数。
    Cross,
    /// 与截线共线的非零段的一端。
    Along,
}
