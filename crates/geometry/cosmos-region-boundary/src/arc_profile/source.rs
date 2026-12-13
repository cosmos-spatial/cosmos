use super::{CircleTraversal, validate_source};
use cosmos_foundation::{Error, ErrorCode, ErrorStage, Result};
use cosmos_support_checker::DirectedFragment;

/// 有独立起讫的圆行程。普通弧的输入合同与整圆一周分别校验。
#[derive(Clone, Copy)]
pub enum CircularSource {
    Arc(DirectedFragment),
    Traversal(CircleTraversal),
}

impl CircularSource {
    pub fn validate(self) -> Result<()> {
        match self {
            Self::Arc(fragment) => validate_source(fragment),
            Self::Traversal(path) if path.center == path.start => Err(Error {
                code: ErrorCode::ContractMismatch,
                stage: Some(ErrorStage::InputValidation), input_index: None,
            }),
            Self::Traversal(_) => Ok(()),
        }
    }
}
