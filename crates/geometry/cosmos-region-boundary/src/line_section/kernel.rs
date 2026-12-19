//! 载圆的闭弧查询和根记录仅在当前片同步可用。
use super::Mark;
use crate::line_frame::Arithmetic;
use cosmos_foundation::Result;

/// @pre on_arc 只接收当前载圆上的点，工作区包含该片所需的活动前缀。
/// @post record 必须在本片回收前保存参数值，任何失败终止本次构造。
pub trait Receiver<K: Arithmetic> {
    fn on_arc(&self, w: &mut K, point: [K::V;2]) -> Result<bool>;
    fn record(&mut self, w: &K, t: K::V, mark: Mark) -> Result<()>;
}
