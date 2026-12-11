use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common::observe;
use super::OwnedSourceTreeLayout;

/// 只读头，缺头为 CandidateRejected；O(1)，无申请或共享写。
fn read_header(packed: &[u64]) -> Result<u64> {
    let index = 0;
    let found = packed.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::CandidateRejected)),
    }
}

/// 先取消、读头、规划、核精确长度，再从同一块借出键与树。
/// 任意正确形状内容均可成功，不证明树或键来源。缺头/长短失配为
/// CandidateRejected，容量错误保持，布局证明后的拆片矛盾为 IIV。
/// 所有返回借用绑定原 packed；O(1)，无申请、写入、缓存或认证。
pub fn decode_owned_source_tree<'p>(packed: &'p [u64], token: CancellationToken<'_>)
    -> Result<(OwnedSourceTreeLayout, &'p [u64], &'p [u64])>
{
    let observed = observe(token);
    observed?;
    let header = read_header(packed);
    let n = header?;
    let requested = OwnedSourceTreeLayout::new(n);
    let layout = requested?;
    let layout_ref = &layout;
    let actual = packed.len();
    let expected = layout_ref.element_count();
    let invalid = actual != expected;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let tree_start = layout_ref.tree_start();
    let key_range = 1..tree_start;
    let key_slice = packed.get(key_range);
    let keys = match key_slice { Some(value) => value, None => return Err(Error::new(ErrorCode::InternalInvariantViolation)) };
    let tree_range = tree_start..;
    let tree_slice = packed.get(tree_range);
    let tree = match tree_slice { Some(value) => value, None => return Err(Error::new(ErrorCode::InternalInvariantViolation)) };
    let parts = (layout, keys, tree);
    Ok(parts)
}
