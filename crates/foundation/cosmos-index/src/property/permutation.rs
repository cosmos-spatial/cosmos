use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::LoanBuffer;
use crate::{Domain, PermutationView, check_permutation};
use super::U64PropertyView;

impl<'d, K> U64PropertyView<'d, '_, K> {
    /// 从真实属性域完整检查任意新到旧排列，无需再次排序。
    /// 直接沿用check_permutation的取消、双射、容量、错误和O(n)合同；
    /// 借住实际两域、order和inverse，marks不进入结果寿命。不分配、
    /// 无回调或共享写。该适配仍允许自同构；另建属性版本的迁移入口拒绝同域。
    pub fn permutation<'n, 'p, 'q, 'bq, 'bm>(
        &self, new_domain: &'n Domain<K>, order: &'p [u64],
        inverse: &'q mut LoanBuffer<'bq, u64>, marks: LoanBuffer<'bm, u8>,
        cancel: CancellationToken<'_>,
    ) -> Result<PermutationView<'d, 'n, 'p, 'q, K>> where 'bq: 'q {
        check_permutation(self.domain, new_domain, order, inverse, marks, cancel)
    }
}
