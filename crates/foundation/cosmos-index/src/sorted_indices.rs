use cosmos_foundation::Result;
use crate::{Position, U64KeySource};
use crate::u64_common::{read_u64, to_usize};
use cosmos_foundation::CancellationToken;
use cosmos_memory::LoanBuffer;
use crate::{Domain, PermutationView, check_permutation};

/// 完整稳定排序产生的只读索引视图；外部不能拼装或可写导出。
///
/// 同时借来源和两个工作loan的共同外层寿命；秩不同于原位置。该结果是
/// 原语TCB产物，后继结构仍须独立Checker核覆盖、有序、稳定和来源绑定。
pub struct SortedIndices<'s, 'a: 's, 'w, K> {
    pub(crate) source: &'s U64KeySource<'a, K>,
    pub(crate) order: &'w [u64],
}

impl<'s, 'a: 's, 'w, K> SortedIndices<'s, 'a, 'w, K> {
    /// 将真实排序来源和只读order完整检查为双域排列，不跳过重复/范围检查。
    ///
    /// 两域长度须相等；工作容量、取消和候选错误沿check_permutation返回。
    /// 时间O(n+ceil(n/8))，辅助存储为外借逆表/位图；无申请或并发共享写。
    /// 返回视图借真实source域、目标域、order与逆表，不证明图或任意属性关联。
    pub fn permutation<'n, 'q, 'bq, 'bm>(
        &self, new_domain: &'n Domain<K>, inverse: &'q mut LoanBuffer<'bq, u64>,
        marks: LoanBuffer<'bm, u8>, cancel: CancellationToken<'_>,
    ) -> Result<PermutationView<'s, 'n, 'w, 'q, K>> where 'bq: 'q {
        let source = self.source;
        let old_domain = source.domain();
        let order = self.order;
        check_permutation(old_domain, new_domain, order, inverse, marks, cancel)
    }
}

impl<'s, K> SortedIndices<'s, '_, '_, K> {
    /// 完整排序域长度，O(1)。
    pub fn len(&self) -> u64 { self.source.len() }

    /// 从范围内秩恢复实际原位置；末端秩返回IIV，O(1)，无申请。
    /// 返回位置仅借source，允许其独立于本视图继续存活。
    pub fn source_at(&self, rank: u64) -> Result<Position<'s, K>> {
        let converted = to_usize(rank);
        let machine_rank = converted?;
        let read = read_u64(self.order, machine_rank);
        let source_index = read?;
        self.source.position(source_index)
    }

    pub(crate) fn key_at_rank(&self, rank: usize) -> Result<u64> {
        let read = read_u64(self.order, rank);
        let source_index = read?;
        self.source.key_raw(source_index)
    }
}
