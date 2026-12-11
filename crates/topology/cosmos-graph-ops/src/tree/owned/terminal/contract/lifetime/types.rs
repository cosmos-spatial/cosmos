use cosmos_foundation::Result;
use cosmos_runtime::LedgerSnapshot;
/// 未实现Copy/Clone的类型域，不存入结果载荷。
pub(in crate::tree::owned::terminal::contract) struct LifetimeKind;
/// 仅本lifetime子树能构造，适用同序列固定[11,29,11]的唯一原G。
pub(in crate::tree::owned::terminal::contract) struct ReadPlan{pub(super) borrowed:u64,pub(super) control:u64,pub(super) limit:u64}
pub(super) type Words=[u64;3];
/// 结束全部读取owner并seal后的完整观察。
pub(in crate::tree::owned::terminal::contract) struct ReadOutcome{pub(in crate::tree::owned::terminal::contract) read:Result<Words>,pub(in crate::tree::owned::terminal::contract) snapshot:LedgerSnapshot}
