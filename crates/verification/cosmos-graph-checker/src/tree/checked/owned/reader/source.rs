use cosmos_foundation::Result;
use cosmos_index::Position;
use super::super::OwnedSourceTreeReader;
impl<K> OwnedSourceTreeReader<'_, K> {
    /// 自持键的真实出现数；O(1)，不重绑身份。
    pub fn source_count(&self) -> u64 { let source = &self.source; source.len() }
    /// 建立借当前新Source的位置；越界IIV，O(1)，无申请或共享写。
    pub fn source_position(&self, index: u64) -> Result<Position<'_, K>> {
        let source = &self.source;
        source.position(index)
    }
    /// 先核实际新Source身份再读精确键；异源ContractMismatch，O(1)，无申请/写。
    pub fn read_source(&self, position: Position<'_, K>) -> Result<u64> {
        let source = &self.source;
        source.read(position)
    }
}
