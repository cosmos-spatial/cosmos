use cosmos_foundation::{Error, ErrorCode};
use cosmos_diagnostics::{NumberFact, Trigger};
use cosmos_runtime::LedgerSnapshot;

/// 本次分配点失败留下的有限标量。与真实 Error 一同保留到清理后报告。
#[derive(Clone, Copy)]
pub(crate) struct RequestFailure {
    error: Error,
    pub(crate) bytes: u64,
    available: Option<u64>,
}

impl RequestFailure {
    pub(crate) fn capture(error: Error, bytes: u64, snapshot: LedgerSnapshot) -> Option<Self> {
        let available = match error.code {
            ErrorCode::AllocationFailed => None,
            ErrorCode::BudgetExceeded => {
                // BudgetedBuffer 对该失败的锁定保持原账目；snapshot 是该申请点的真实值。
                let occupied = snapshot
                    .borrowed
                    .checked_add(snapshot.used)?
                    .checked_add(snapshot.pending)?;
                Some(snapshot.reserved.checked_sub(occupied)?)
            }
            _ => return None,
        };
        Some(Self {
            error,
            bytes,
            available,
        })
    }

    pub(crate) fn matches(self, error: Error) -> bool {
        self.error == error
    }

    pub(crate) fn trigger(self) -> Trigger {
        match self.available {
            Some(available) => Trigger::ByteBudget {
                requested: NumberFact::Known(self.bytes),
                available: NumberFact::Known(available),
            },
            None => Trigger::AllocationRequest {
                bytes: NumberFact::Known(self.bytes),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_runtime::ResourceLedger;

    #[test]
    fn allocation_error_fact_keeps_request_without_inventing_budget_failure() {
        let ledger = ResourceLedger::new(90, 8, 100, 100).unwrap();
        let observed = ledger.snapshot();
        let failure = Error::new(ErrorCode::AllocationFailed);
        let request = RequestFailure::capture(failure, 2, observed).unwrap();
        assert!(request.matches(failure));
        assert_eq!(
            request.trigger(),
            Trigger::AllocationRequest {
                bytes: NumberFact::Known(2)
            }
        );
        assert!(RequestFailure::capture(Error::new(ErrorCode::Cancelled), 2, observed).is_none());
        assert!(
            RequestFailure::capture(
                Error::new(ErrorCode::RepresentationCapacityExceeded),
                2,
                observed
            )
            .is_none()
        );
    }
}
