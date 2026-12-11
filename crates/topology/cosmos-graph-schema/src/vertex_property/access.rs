use crate::property_presence::read_presence;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::Position;
use crate::{VertexKind, common};
use super::{VertexU64PropertyView, PartialVertexU64PropertyView};

impl VertexU64PropertyView<'_, '_, '_> {
    /// 取真实来源顶点数，不保存第二份长度；O(1)，不证明存储可申请。
    pub fn len(&self) -> u64 {
        let source = self.source;
        let domain = source.vertex_domain();
        domain.len()
    }

    /// 先实际resolve身份/范围，再受检转换并读取精确u64原值。
    ///
    /// 外源为ContractMismatch；转换为表示容量错误、内部列越界IIV。范围外
    /// 位置由真实Domain.position先拒绝，不开放伪造入口。O(1)，无申请、
    /// 取消轮询、回调或共享写入；来源与列借用保持，0/MAX均为普通值。
    pub fn read(&self, vertex: Position<'_, VertexKind>) -> Result<u64> {
        let source = self.source;
        let domain = source.vertex_domain();
        let resolved = domain.resolve(vertex);
        let index64 = resolved?;
        let converted = common::to_usize(index64);
        let index = converted?;
        common::read64(self.values, index)
    }
}

impl PartialVertexU64PropertyView<'_, '_, '_, '_> {
    /// 取真实来源顶点数，包含正常缺省项；O(1)，不按有效标记缩短。
    pub fn len(&self) -> u64 {
        let source = self.source;
        let domain = source.vertex_domain();
        domain.len()
    }

    /// 先resolve真实域及受检换算，再读标记；缺省不能绕过身份拒绝。
    ///
    /// 0为正常None、1为Some原值（含0/MAX），不将None当失败或取消。
    /// 外源ContractMismatch、转换失败表示容量错误，合法视图内部越界或
    /// 坏标记为IIV。O(1)，无申请、轮询、回调或共享写入，不改变任一借用。
    pub fn read(&self, vertex: Position<'_, VertexKind>) -> Result<Option<u64>> {
        let source = self.source;
        let domain = source.vertex_domain();
        let resolved = domain.resolve(vertex);
        let index64 = resolved?;
        let converted = common::to_usize(index64);
        let index = converted?;
        let marked = read_presence(self.present, index);
        let marker = marked?;
        let answer: Option<u64> = match marker {
            0 => None,
            1 => {
                let fetched = common::read64(self.values, index);
                let value = fetched?;
                Some(value)
            }
            _ => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
        };
        Ok(answer)
    }
}
