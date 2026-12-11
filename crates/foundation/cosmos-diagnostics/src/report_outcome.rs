use crate::{RecordKind, FormationFailure, StderrOutcome};

/// 诊断自身终态；不替换业务 Error，不认证业务清理或送达。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReportOutcome {
    SuppressedCancellation,
    NotFormed { detailed: FormationFailure, simplified: FormationFailure },
    BackendFinished { kind: RecordKind, outcome: StderrOutcome },
}
