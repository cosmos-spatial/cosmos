use crate::{ffi::query::operation, status::Result};
use cosmos_api::RegionBooleanOperation;

/// 只有正则布尔及其追溯接收操作码，普通交不允许附带另一个选面规则。
pub(super) enum Request<T> {
    Regular(T),
    Ordinary,
    Contacts,
    Trace(T),
}

impl Request<u32> {
    /// 在入口观察取消之后再解码，非法操作码不落入普通交分支。
    pub(super) fn decode(self) -> Result<Request<RegionBooleanOperation>> {
        Ok(match self {
            Self::Regular(op) => Request::Regular(operation(op)?),
            Self::Ordinary => Request::Ordinary,
            Self::Contacts => Request::Contacts,
            Self::Trace(op) => Request::Trace(operation(op)?),
        })
    }
}
