use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};

pub(super) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// 只补充该调用边界已知的取消阶段。既有上下文和其他错误原样返回。
pub(super) fn cancel_at(stage:ErrorStage)->impl Fn(Error)->Error+Copy {
    move |mut error| {
        if error.code==ErrorCode::Cancelled && error.stage.is_none() {error.stage=Some(stage);}
        error
    }
}

pub(super) fn observe_at(cancel:CancellationToken<'_>,stage:ErrorStage)->Result<()> {
    observe(cancel).map_err(cancel_at(stage))
}

pub(super) fn rejected() -> Error {
    Error::new(ErrorCode::CandidateRejected)
}

pub(super) fn require(condition: bool) -> Result<()> {
    if condition { Ok(()) } else { Err(rejected()) }
}

pub(super) fn capacity_error() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
