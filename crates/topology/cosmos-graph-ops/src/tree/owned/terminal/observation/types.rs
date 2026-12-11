use cosmos_diagnostics::{TerminalFailureFacts,ReportOutcome};
use super::kinds::{Phase,Count};
/// 只记录观察协议故障，不影响真实报告或业务错误。
pub(in crate::tree::owned::terminal) struct TraceFaults{pub(in crate::tree::owned::terminal) reset:bool,pub(in crate::tree::owned::terminal) reentry:bool,pub(in crate::tree::owned::terminal) duplicate:bool,pub(in crate::tree::owned::terminal) unpaired:bool,pub(in crate::tree::owned::terminal) finish:bool}
/// 直接移动真实Facts和原Outcome，不要求Copy/Clone。
pub(in crate::tree::owned::terminal) struct ReportCapture{pub(in crate::tree::owned::terminal) facts:TerminalFailureFacts,pub(in crate::tree::owned::terminal) outcome:ReportOutcome}
/// 一个局部Cell的完整值；无owner，首条记录永不覆盖。
pub(in crate::tree::owned::terminal) struct Trace{pub(in crate::tree::owned::terminal) phase:Phase,pub(in crate::tree::owned::terminal) begins:Count,pub(in crate::tree::owned::terminal) ends:Count,pub(in crate::tree::owned::terminal) faults:TraceFaults,pub(in crate::tree::owned::terminal) record:Option<ReportCapture>}
impl Trace{
 /// 仅const初始化；完整Disabled对象仍计入测试H。
 pub(in crate::tree::owned::terminal) const fn disabled()->Self{Self{phase:Phase::Disabled,begins:Count::Zero,ends:Count::Zero,faults:TraceFaults{reset:false,reentry:false,duplicate:false,unpaired:false,finish:false},record:None}}
}
