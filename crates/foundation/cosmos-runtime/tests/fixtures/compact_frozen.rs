use cosmos_foundation::CancellationToken;
use cosmos_memory::Frozen;
use cosmos_runtime::BudgetedBuffer;
fn rejected(owner: BudgetedBuffer<'_,u32,Frozen>) {
    let _ = owner.try_compact(CancellationToken::empty());
}
fn main() {}
