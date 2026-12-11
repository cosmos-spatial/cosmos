/// 一条预形成记录的有限输出终态；不覆盖或替换原始业务 Error。
///
/// WrittenAndFlushed 仅表示两个 CRT 返回值成功，不保证必达或持久化。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StderrOutcome {
    EmptyRecord,
    ModeRejected,
    ErrnoReadFailed,
    ThreadStateFailed,
    StreamUnavailable,
    WriteNotComplete,
    FlushFailed,
    WrittenAndFlushed,
}
