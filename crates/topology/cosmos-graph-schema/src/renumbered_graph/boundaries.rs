use cosmos_foundation::{Error, ErrorCode, Result};
use super::DirectedRenumberedGraphLayout;
/// 完整Option及成功借用显式保留；内部越界IIV，O(1)，无申请或panic。
pub(super) fn read_boundary(bounds: &[usize], index: usize) -> Result<usize> {
    let found = bounds.get(index);
    match found { Some(slot) => { let value = *slot; Ok(value) },
        None => { let error = Error::new(ErrorCode::InternalInvariantViolation); Err(error) } }
}
pub(super) fn write_boundary(bounds: &mut [usize], index: usize, value: usize) -> Result<()> {
    let found = bounds.get_mut(index);
    match found { Some(slot) => { *slot = value; Ok(()) },
        None => { let error = Error::new(ErrorCode::InternalInvariantViolation); Err(error) } }
}
impl DirectedRenumberedGraphLayout {
    /// 仅组件内固定段号调用；先核范围再读两界，内部错误IIV，O(1)。
    pub(super) fn range(&self, index: usize) -> Result<(usize, usize)> {
        let invalid = index >= 23;
        if invalid { let error = Error::new(ErrorCode::InternalInvariantViolation); return Err(error); }
        let bounds: &[usize] = &self.boundaries;
        let mut numeric = read_boundary(bounds, index); let start = numeric?;
        let next = index + 1; numeric = read_boundary(bounds, next); let end = numeric?;
        let pair = (start, end); Ok(pair)
    }
}
