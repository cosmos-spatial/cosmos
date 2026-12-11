use cosmos_foundation::{Error, ErrorCode, Result};
use crate::checked;

/// 计算packed中一个字：完整left列后接完整right列，不读写存储。
///
/// nodes来自实际SourceTreeLayout。先判列后减nodes，再核node<nodes；空树
/// 和slot>=2nodes均返回IIV，不执行孩子运算。非空 branches=N/2=n−1，
/// 分支i<branches给出2i+1/2i+2；最大右孩子<=N−1，故usize运算可表示。
/// 叶的left为i−branches、right为0；减法先判非分支，精确转换沿已有助手。
/// 时间/控制空间O(1)，无申请、回调、生命周期持有或共享写入，不认证树结构。
pub(super) fn word_at(nodes: usize, slot: usize) -> Result<u64> {
    let right = slot >= nodes;
    let node = if right { slot - nodes } else { slot };
    let invalid = node >= nodes;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let branches = nodes / 2;
    let branch = node < branches;
    let value;
    if branch {
        let doubled = node + node;
        value = if right { doubled + 2 } else { doubled + 1 };
    } else {
        value = if right { 0 } else { node - branches };
    }
    checked::to_u64(value)
}
