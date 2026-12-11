use core::marker::PhantomData;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::decode_owned_source_tree;
use cosmos_index::U64KeySource;
use super::{OwnedSourceTreeResult, OwnedSourceTreeReader};
impl<K> OwnedSourceTreeResult<K> {
    /// 显式可失败共享，不复制块或申请新控制；失败保持原句柄。
    /// 每次CAS O(1)，竞争总延迟无固定界；O(1)控制空间，无载荷或共享非原子写。
    pub fn try_clone(&self) -> Result<Self> {
        let owner_ref = &self.owner;
        let cloned = owner_ref.try_clone();
        let owner = cloned?;
        let marker = PhantomData;
        let assembled = Self { owner, marker };
        Ok(assembled)
    }
    /// 从自持完整块建立独立新来源Reader；不复活原Source身份或形成自引用。
    /// 已发布形状/来源构造矛盾均映射IIV；O(1)，只借当前结果，无申请/写入。
    pub fn reader(&self) -> Result<OwnedSourceTreeReader<'_, K>> {
        let owner_ref = &self.owner;
        let packed = owner_ref.as_slice();
        let token = const { CancellationToken::empty() };
        let decoded = decode_owned_source_tree(packed, token);
        match decoded {
            Ok(parts) => {
                let (_layout, keys, tree) = parts;
                let constructed = U64KeySource::new(keys);
                match constructed {
                    Ok(source) => {
                        let assembled = OwnedSourceTreeReader { source, tree };
                        Ok(assembled)
                    }
                    Err(_rejected) => Err(Error::new(ErrorCode::InternalInvariantViolation)),
                }
            }
            Err(_rejected) => Err(Error::new(ErrorCode::InternalInvariantViolation)),
        }
    }
}

#[cfg(test)]
#[path = "contract/read_host.rs"]
mod read_contract;
