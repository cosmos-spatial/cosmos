//! 私有首条失败事实；Error 仍只由原 Result 返回，记录不授予任何业务权限。
use cosmos_diagnostics::{Module,Site,Position,Trigger,Input,NumberFact};

/// 自持有限值，不借输入/Request、不保存Error或owner；成功路径不写。
pub(super) struct ObservedGraphFailure {
    pub module:Module,pub site:Site,pub position:Position,pub trigger:Trigger,pub input:Input,pub current_request:NumberFact,
}
pub(super) type FailureSlot=Option<ObservedGraphFailure>;

/// 只在当前即将返回Err的直接边界调用；保留已有深层事实，不使业务继续。
/// 时间、控制空间O(1)，无分配/回调/共享状态；slot不参与业务裁决或错误选择。
pub(super) fn record_first_failure(slot:&mut FailureSlot,module:Module,site:Site,position:Position,trigger:Trigger,input:Input,current_request:NumberFact){
    let empty=match slot{None=>true,Some(_)=>false};
    if empty{let context=ObservedGraphFailure{module,site,position,trigger,input,current_request};let recorded=Some(context);*slot=recorded;}
}
