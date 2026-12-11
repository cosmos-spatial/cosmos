/// 只由具名私有宿主使用；不进入公开API。
#[derive(Copy,Clone)]
pub(super) enum StageKind{PreparedCancel,Budget,PreparedPending,BudgetPending}
