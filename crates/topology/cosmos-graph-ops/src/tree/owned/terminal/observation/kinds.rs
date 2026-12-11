/// 每调用局部观察状态，不形成跨调用服务。
#[derive(Copy,Clone)]
pub(in crate::tree::owned::terminal) enum Phase{Disabled,Armed,InReport,Complete}
/// 饱和分类避免整数溢出；Many至少两次，不能按One验收。
#[derive(Copy,Clone)]
pub(in crate::tree::owned::terminal) enum Count{Zero,One,Many}
/// 宿主结束时的具名预期。
#[derive(Copy,Clone)]
pub(in crate::tree::owned::terminal) enum Expected{ZeroReports,OneReport}
/// 观察设施自身的有限合成输入，不当作业务报告证据。
#[derive(Copy,Clone)]
pub(super) enum ProbeKind{Duplicate,Reentry,FinishTwice,ResetArmed}
