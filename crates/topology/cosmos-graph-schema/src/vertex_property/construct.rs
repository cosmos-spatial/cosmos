use crate::property_presence::check_presence_step;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{DirectedGraphSource, common};
use super::{VertexU64PropertyView, PartialVertexU64PropertyView};

impl<'s, 'i, 'v> VertexU64PropertyView<'s, 'i, 'v> {
    /// 先观察取消，再将真实顶点数受检换算为usize并核完整值列形状。
    ///
    /// 取消为Cancelled、转换失败为表示容量错误、长度不同为CandidateRejected；
    /// 成功只声明本次原始列与该Source绑定，不认证此前业务来源。空列也先取消。
    /// 失败不形成视图或修改输入；O(1)时间/额外空间，无申请、回调、共享写入。
    /// 值为精确u64，无缺省哨兵；返回值分别借住Source及values，无static前件。
    pub fn from_source(source: &'s DirectedGraphSource<'i>, values: &'v [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        let observed = common::observe(cancel);
        observed?;
        let domain = source.vertex_domain();
        let n = domain.len();
        let converted = common::to_usize(n);
        let count = converted?;
        let actual_values = values.len();
        let different = actual_values != count;
        if different { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let assembled = Self { source, values };
        Ok(assembled)
    }
}

impl<'s, 'i, 'm, 'v> PartialVertexU64PropertyView<'s, 'i, 'm, 'v> {
    /// 先取消、受检顶点数、先值长后标记长，再完整验证所有标记属于0/1。
    ///
    /// 形状或坏标记为CandidateRejected；容量转换失败为表示容量错误，取消
    /// 保持原输入且不形成部分视图。每步入口观察取消，至多256项；空部分也
    /// 执行一次空步，末非空步完成后直接成功，不添尾轮询。时间O(n)、额外
    /// 控制O(1)，n为顶点数；无申请/回调/共享写，分别保活Source、标记和值。
    /// 缺省只由0表达，值域完整u64，首次关联不追认先前业务历史或签发检查。
    pub fn from_source(source: &'s DirectedGraphSource<'i>, present: &'m [u8], values: &'v [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        let observed = common::observe(cancel);
        observed?;
        let domain = source.vertex_domain();
        let n = domain.len();
        let converted = common::to_usize(n);
        let count = converted?;
        let actual_values = values.len();
        let mut different = actual_values != count;
        if different { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let actual_presence = present.len();
        different = actual_presence != count;
        if different { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let mut cursor = 0;
        loop {
            let stepped = check_presence_step(present, &mut cursor, cancel);
            let complete = stepped?;
            if complete { break; }
        }
        let assembled = Self { source, present, values };
        Ok(assembled)
    }
}
