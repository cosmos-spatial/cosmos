/// 输入入口的片段合同，同时选择适用的隔离窗口证明。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum InputDomain {
    SegmentsOnly,
    LineArc,
}
