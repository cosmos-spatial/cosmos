use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_index::Domain;
use crate::common::{observe, to_u64};
use super::{DirectedGraphSource, step::source_step};

impl<'i> DirectedGraphSource<'i> {
    /// 完整检查两端点列后建立新的真实来源，不从边推导顶点集合。
    ///
    /// 入口及每个至多 256 项步骤先观察取消；空图也观察入口取消。两列不同
    /// 长或端点不在 [0,n) 返回 CandidateRejected；转换失败返回容量错误。
    /// 成功才形成两个新域；失败无来源值、输入保持。n 可为 u64::MAX，
    /// 不隐含布局或存储可构造。时间 O(m)、额外控制空间 O(1)，m 为边数；
    /// 无分配、回调、panic 或共享写入，不保证平台取消响应时延。
    pub fn new(n: u64, sources: &'i [u64], targets: &'i [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        let observed = observe(cancel);
        observed?;
        let source_len = sources.len();
        let target_len = targets.len();
        let different = source_len != target_len;
        if different { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let converted = to_u64(source_len);
        let m = converted?;
        let mut cursor = 0;
        loop {
            let stepped = source_step(n, sources, targets, &mut cursor, cancel);
            let complete = stepped?;
            if complete { break; }
        }
        let vertices = Domain::new(n);
        let edges = Domain::new(m);
        let assembled = Self { vertices, edges, sources, targets };
        Ok(assembled)
    }
}
