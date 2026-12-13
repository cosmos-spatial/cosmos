use super::Object;

/// 每个移交入口只接受自己能解释的报告。来源语义不同，成品均为原有代数区域。
pub(crate) enum TraceKind {
    Round,
    MixedChain,
    Coverage,
}

impl TraceKind {
    pub(super) fn accepts(self, object: &Object) -> bool {
        match self {
            Self::Round => matches!(object, Object::RoundTrace(_) | Object::RoundBooleanTrace(_)),
            Self::MixedChain => matches!(object, Object::MixedChainTrace(_)),
            Self::Coverage => matches!(object, Object::CoverageTrace(_)),
        }
    }
}
