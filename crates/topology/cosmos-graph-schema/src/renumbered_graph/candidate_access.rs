use cosmos_foundation::{Error, ErrorCode, Result};
use super::{DirectedRenumberedGraphCandidateView, boundaries::read_boundary};
impl<'p> DirectedRenumberedGraphCandidateView<'p> {
    /// 固定内部段号经受检边界及两次split取得真实片，内部坏界IIV。
    /// O(1)，不复制或申请；返回寿命来自底层片，移动Candidate不使片失效。
    fn part(&self, index: usize) -> Result<&'p [u64]> {
        let layout = &self.layout; let ranged = layout.range(index); let range = ranged?;
        let (start,end) = range; let invalid = start > end;
        if invalid { let error = Error::new(ErrorCode::InternalInvariantViolation); return Err(error); }
        let length = end - start;
        let first = self.packed.split_at_checked(start);
        let first_pair = match first { Some(first_pair) => first_pair, None => { let error = Error::new(ErrorCode::InternalInvariantViolation); return Err(error); } };
        let (prefix,tail) = first_pair; let _ = prefix;
        let second = tail.split_at_checked(length);
        let second_pair = match second { Some(second_pair) => second_pair, None => { let error = Error::new(ErrorCode::InternalInvariantViolation); return Err(error); } };
        let (part,suffix) = second_pair; let _ = suffix; Ok(part)
    }
    pub fn header(&self) -> Result<&'p [u64]> { let returned = self.part(0); returned }
    pub fn sources(&self) -> Result<&'p [u64]> { let returned = self.part(1); returned }
    pub fn targets(&self) -> Result<&'p [u64]> { let returned = self.part(2); returned }
    pub fn csr_offsets(&self) -> Result<&'p [u64]> { let returned = self.part(3); returned }
    pub fn out_edge_ids(&self) -> Result<&'p [u64]> { let returned = self.part(4); returned }
    pub fn metadata(&self) -> Result<&'p [u64]> { let returned = self.part(5); returned }
    pub fn vertex_order(&self) -> Result<&'p [u64]> { let returned = self.part(6); returned }
    pub fn vertex_inverse(&self) -> Result<&'p [u64]> { let returned = self.part(7); returned }
    pub fn edge_order(&self) -> Result<&'p [u64]> { let returned = self.part(8); returned }
    pub fn edge_inverse(&self) -> Result<&'p [u64]> { let returned = self.part(9); returned }
    pub fn vertex_full(&self) -> Result<&'p [u64]> { let returned = self.part(10); returned }
    pub fn vertex_present(&self) -> Result<&'p [u64]> { let returned = self.part(11); returned }
    pub fn vertex_partial(&self) -> Result<&'p [u64]> { let returned = self.part(12); returned }
    pub fn edge_full(&self) -> Result<&'p [u64]> { let returned = self.part(13); returned }
    pub fn edge_present(&self) -> Result<&'p [u64]> { let returned = self.part(14); returned }
    pub fn edge_partial(&self) -> Result<&'p [u64]> { let returned = self.part(15); returned }
    pub fn vertex_origin_offsets(&self) -> Result<&'p [u64]> { let returned = self.part(16); returned }
    pub fn vertex_origin_targets(&self) -> Result<&'p [u64]> { let returned = self.part(17); returned }
    pub fn edge_origin_offsets(&self) -> Result<&'p [u64]> { let returned = self.part(18); returned }
    pub fn edge_origin_targets(&self) -> Result<&'p [u64]> { let returned = self.part(19); returned }
    pub fn edge_vertex_targets(&self) -> Result<&'p [u64]> { let returned = self.part(20); returned }
    pub fn vertex_edge_present(&self) -> Result<&'p [u64]> { let returned = self.part(21); returned }
    pub fn vertex_edge_targets(&self) -> Result<&'p [u64]> { let returned = self.part(22); returned }
    pub fn csr_prefix(&self) -> Result<&'p [u64]> {
        let layout = &self.layout; let bounds: &[usize] = &layout.boundaries;
        let numeric = read_boundary(bounds,5); let end = numeric?;
        let split = self.packed.split_at_checked(end);
        let pair = match split { Some(pair) => pair, None => { let error = Error::new(ErrorCode::InternalInvariantViolation); return Err(error); } };
        let (prefix,suffix) = pair; let _ = suffix; Ok(prefix)
    }
}
