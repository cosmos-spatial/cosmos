//! 只收集已有唯一公式，不复制Bitmap、Loan、Layout或Runtime查询计算。

use crate::permutation_cost::bitmap::{self,BitmapCosts};
use crate::u64_cost::{layout,leaves::{self,Leaves},loan::{self,LoanCosts},old_query};

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    pub bitmap: [Option<u64>;4],
    pub layout: [Option<u64>;2],
    pub two_buffer_cost_query: Option<u64>,
}

/// 整体Bitmap先核成功再选字段；未选中子项失败不能被投影隐藏。
/// 固定项数下O(1)，无分配、状态变化或生命周期/权限转移。
pub(super) const fn from_bitmap(bitmap: Option<BitmapCosts>, layout: [Option<u64>;2], query: Option<u64>) -> Option<Inputs> {
    let bitmap = take_cost!(bitmap);
    Some(Inputs {
        bitmap: [Some(bitmap.bytes),Some(bitmap.prepare),Some(bitmap.reset),Some(bitmap.mark)],
        layout,two_buffer_cost_query: query,
    })
}

/// 真实收集路径完整解包Loan后才调用Bitmap唯一计算；整体失败返回None。
/// 所有泛型固定为u8，保留原失败语义；O(1)，const辅助表不作为运行期状态。
pub(super) const fn from_loan(leaf: &Leaves, loan: Option<LoanCosts>) -> Option<Inputs> {
    let loan = take_cost!(loan);
    from_bitmap(bitmap::compute(leaf,&loan),
        [layout::compute::<u8>(),layout::allocation_query::<u8>()],old_query::compute())
}

pub(super) const fn compute() -> Option<Inputs> {
    let leaf = take_cost!(leaves::compute());
    from_loan(&leaf,loan::compute::<u8>())
}
