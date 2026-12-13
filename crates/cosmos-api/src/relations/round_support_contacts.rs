use crate::{CancellationToken, Result, RoundSupport};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::{RoundSupportContact, RoundSupportContacts};

/// 找出同一批加宽点、直段、弧和整圆周中有普通交的所有不同原号对，并给出最高维。
pub fn round_support_contacts(input: &[RoundSupport]) -> Result<RoundSupportContacts> {
    round_support_contacts_with_cancel(input, CancellationToken::empty())
}

/// @brief 普通交按有限点、非零曲段和有面积的覆盖分别报告。
/// @pre 同坐标系且数量适合 u32。零直径为空材料，仍验证原始支撑。
/// @post 每对零基原号 i<j 只列一次。重复出现各自参与，行顺序不作保证。
/// 最高维只回答普通交所含的最大维度，失败不交付前缀。
/// @complexity N 个原图元、B 个无序闭盒对、K 对接触，时间 O((N+B) log(N+1))，
/// 暂存与结果 O(N+K) 加有界数值区。密集时 B 与 K 可能均达 N(N−1)/2。
/// @thread_safety 同步只读，工作区在本次调用独占。结果自持。
pub fn round_support_contacts_with_cancel(
    input: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<RoundSupportContacts> {
    let outer = size_of::<(
        [&[RoundSupport]; 3], [u64; 3], [CancellationToken<'_>; 3], [Result<RoundSupportContacts>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_round_support_contacts(input, cancel, outer)
}
